#![allow(unsafe_code)]

use std::sync::{Arc, Mutex};

#[cfg(target_os = "android")]
use jni::strings::JNIString;

use glasswork_game::android_pads::AndroidPads;
use glasswork_game::controls::Controls;
use winit::event::{ElementState, WindowEvent};
use winit::keyboard::{NativeKeyCode, PhysicalKey};

type PadAxisQueue = Arc<Mutex<Vec<(i32, i32, f32)>>>;

static PAD_AXIS_QUEUE: Mutex<Option<PadAxisQueue>> = Mutex::new(None);

type PadWaker = Arc<dyn Fn() + Send + Sync>;

static PAD_WAKER: Mutex<Option<PadWaker>> = Mutex::new(None);

#[unsafe(no_mangle)]
extern "C" fn Java_org_glasswork_pads_GlassworkActivity_onPadAxis(
    _env: *mut std::ffi::c_void,
    _this: *mut std::ffi::c_void,
    device_id: std::os::raw::c_int,
    axis: std::os::raw::c_int,
    value: f32,
) {
    let Some(queue) = PAD_AXIS_QUEUE.lock().ok().and_then(|q| q.clone()) else {
        return;
    };
    push_axis(&queue, (device_id, axis, value));
}

fn push_axis(queue: &PadAxisQueue, sample: (i32, i32, f32)) {
    if let Ok(mut items) = queue.lock() {
        items.push(sample);
    }
    let waker = PAD_WAKER.lock().ok().and_then(|w| w.clone());
    if let Some(wake) = waker {
        wake();
    }
}

#[cfg(any(target_os = "android", test))]
pub struct AndroidPadInput {
    pads: AndroidPads,
    seen: Vec<String>,
    queue: PadAxisQueue,
}

#[cfg(any(target_os = "android", test))]
impl AndroidPadInput {
    #[cfg(target_os = "android")]
    pub fn attach(app: &winit::platform::android::activity::AndroidApp) -> Option<Self> {
        let queue: PadAxisQueue = Arc::new(Mutex::new(Vec::new()));
        install_axis_sink(app, &queue);
        log::info!("android pads attached, waiting for gamepad keys through winit");
        Some(AndroidPadInput {
            pads: AndroidPads::new(),
            seen: Vec::new(),
            queue,
        })
    }

    pub fn wake_with(&self, waker: Arc<dyn Fn() + Send + Sync>) {
        if let Ok(mut current) = PAD_WAKER.lock() {
            *current = Some(waker);
        }
    }

    pub fn feed_motion(&mut self, device_id: i32, axis: i32, value: f32) {
        self.pads.motion(device_id, axis, value);
    }

    pub fn poll<A: Copy + PartialEq>(
        &mut self,
        players: &mut [Controls<A>],
        slot: usize,
    ) -> Vec<String> {
        let pending: Vec<(i32, i32, f32)> = match self.queue.lock() {
            Ok(mut items) => std::mem::take(&mut *items),
            Err(_) => Vec::new(),
        };
        for (device_id, axis, value) in pending {
            log::debug!("pad axis device {device_id} axis {axis} value {value}");
            self.pads.motion(device_id, axis, value);
        }
        let lines = self.pads.drain_players(players, slot);
        for line in &lines {
            log::info!("{line}");
        }
        let names = self.pads.names();
        if names != self.seen {
            self.seen = names.clone();
            log::info!("gamepads: {names:?}");
        }
        lines
    }

    fn drain<A: Copy + PartialEq>(&mut self, players: &mut [Controls<A>], slot: usize) {
        let lines = self.pads.drain_players(players, slot);
        for line in lines {
            log::info!("{line}");
        }
        let names = self.pads.names();
        if names != self.seen {
            self.seen = names.clone();
            log::info!("gamepads: {names:?}");
        }
    }

    pub fn feed_key<A: Copy + PartialEq>(
        &mut self,
        event: &WindowEvent,
        players: &mut [Controls<A>],
        slot: usize,
    ) {
        let WindowEvent::KeyboardInput {
            device_id, event, ..
        } = event
        else {
            return;
        };
        let Some(keycode) = android_keycode(event) else {
            return;
        };
        log::debug!(
            "pad key device {:?} keycode {keycode} state {:?}",
            device_id,
            event.state
        );
        self.pads.key(
            device_id_to_i32(device_id),
            keycode,
            event.state == ElementState::Pressed,
        );
        self.drain(players, slot);
    }
}

#[cfg(target_os = "android")]
fn install_axis_sink(app: &winit::platform::android::activity::AndroidApp, queue: &PadAxisQueue) {
    *PAD_AXIS_QUEUE.lock().unwrap() = Some(Arc::clone(queue));
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let result = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        let activity =
            unsafe { jni::objects::JObject::from_raw(env, app.activity_as_ptr().cast()) };
        let class = env.get_object_class(&activity)?;
        let name = JNIString::from("onPadAxis");
        let sig = JNIString::from("(IIF)V");
        let method = unsafe {
            jni::NativeMethod::from_raw_parts(
                &name,
                &sig,
                Java_org_glasswork_pads_GlassworkActivity_onPadAxis as *mut std::ffi::c_void,
            )
        };
        unsafe { env.register_native_methods(class, &[method]) }?;
        Ok(())
    });
    match result {
        Ok(()) => log::info!("android pad axes registered on GlassworkActivity"),
        Err(e) => {
            log::warn!("no GlassworkActivity onPadAxis registration, sticks stay silent: {e:?}")
        }
    }
}

#[cfg(any(target_os = "android", test))]
fn device_id_to_i32(device_id: &winit::event::DeviceId) -> i32 {
    let text = format!("{device_id:?}");
    let id = device_id_in(&text);
    log::debug!("pad device id debug {text:?} parsed {id}");
    id
}

#[cfg(any(target_os = "android", test))]
fn device_id_in(text: &str) -> i32 {
    text.rsplit('(')
        .next()
        .and_then(|tail| tail.split(')').next())
        .and_then(|digits| digits.parse::<i32>().ok())
        .unwrap_or(0)
}

#[cfg(any(target_os = "android", test))]
fn android_keycode(event: &winit::event::KeyEvent) -> Option<i32> {
    match &event.physical_key {
        PhysicalKey::Unidentified(NativeKeyCode::Android(code)) => Some(*code as i32),
        PhysicalKey::Code(winit::keyboard::KeyCode::ArrowUp) => Some(19),
        PhysicalKey::Code(winit::keyboard::KeyCode::ArrowDown) => Some(20),
        PhysicalKey::Code(winit::keyboard::KeyCode::ArrowLeft) => Some(21),
        PhysicalKey::Code(winit::keyboard::KeyCode::ArrowRight) => Some(22),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glasswork_core::keymap::{KeyMap, Mode, PadButton};
    use winit::keyboard::Key;

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Act {
        Fire,
    }

    fn key_event(device: &winit::event::DeviceId, code: u32, down: bool) -> WindowEvent {
        let mut event: winit::event::KeyEvent = unsafe { std::mem::zeroed() };
        event.physical_key = PhysicalKey::Unidentified(NativeKeyCode::Android(code));
        event.logical_key = Key::Unidentified(winit::keyboard::NativeKey::Android(code));
        event.state = if down {
            ElementState::Pressed
        } else {
            ElementState::Released
        };
        WindowEvent::KeyboardInput {
            device_id: *device,
            event,
            is_synthetic: false,
        }
    }

    #[test]
    fn android_key_event_drives_controls_through_feed_key() {
        let mut input = AndroidPadInput {
            pads: AndroidPads::new(),
            seen: Vec::new(),
            queue: Arc::new(Mutex::new(Vec::new())),
        };
        let device = winit::event::DeviceId::dummy();
        let mut players = vec![Controls::new(KeyMap::new().bind(
            PadButton::South,
            Mode::Any,
            Act::Fire,
        ))];
        input.feed_key(&key_event(&device, 96, true), &mut players, 0);
        assert!(players[0].held(Act::Fire));
        input.feed_key(&key_event(&device, 96, false), &mut players, 0);
        assert!(!players[0].held(Act::Fire));
    }

    #[test]
    fn queued_motion_drives_controls_through_poll() {
        use glasswork_core::keymap::KeyMap;
        let mut input = AndroidPadInput {
            pads: AndroidPads::new(),
            seen: Vec::new(),
            queue: Arc::new(Mutex::new(vec![(7, 12, 0.5), (7, 17, 0.25)])),
        };
        let mut players = vec![Controls::<Act>::new(KeyMap::new())];
        let lines = input.poll(&mut players, 0);
        assert!(
            lines.iter().any(|l| l.contains("right_x 0.500")),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|l| l.contains("left_trigger 0.250")),
            "{lines:?}"
        );
        assert!(
            (players[0].look().x - 0.5).abs() < 0.1,
            "{}",
            players[0].look().x
        );
        assert_eq!(
            players[0].pulled(glasswork_game::controls::Side::Left),
            0.25
        );
    }

    #[test]
    fn feed_motion_queues_axis_events() {
        let mut input = AndroidPadInput {
            pads: AndroidPads::new(),
            seen: Vec::new(),
            queue: Arc::new(Mutex::new(Vec::new())),
        };
        input.feed_motion(3, 1, -0.5);
        let mut players = vec![Controls::<Act>::new(KeyMap::new())];
        let lines = input.poll(&mut players, 0);
        assert!(
            lines.iter().any(|l| l.contains("left_y -0.500")),
            "{lines:?}"
        );
    }

    #[test]
    fn a_queued_axis_wakes_the_idle_window() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let woken = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&woken);
        let input = AndroidPadInput {
            pads: AndroidPads::new(),
            seen: Vec::new(),
            queue: Arc::new(Mutex::new(Vec::new())),
        };
        input.wake_with(Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
        }));
        push_axis(&input.queue, (1, 0, 0.5));
        assert_eq!(woken.load(Ordering::SeqCst), 1);
        assert_eq!(input.queue.lock().unwrap().len(), 1);
    }

    #[test]
    fn keys_and_axes_of_one_pad_share_its_device_id() {
        assert_eq!(device_id_in("DeviceId(DeviceId(15))"), 15);
        assert_eq!(device_id_in("DeviceId(DeviceId(-1))"), -1);
        assert_eq!(device_id_in("DeviceId(7)"), 7);
    }

    #[test]
    fn arrow_physical_keys_map_to_dpad() {
        let mut event: winit::event::KeyEvent = unsafe { std::mem::zeroed() };
        event.physical_key = PhysicalKey::Code(winit::keyboard::KeyCode::ArrowLeft);
        assert_eq!(android_keycode(&event), Some(21));
    }
}
