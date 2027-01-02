package org.glasswork.pads

import android.view.InputDevice
import android.view.MotionEvent
import com.google.androidgamesdk.GameActivity

class GlassworkActivity : GameActivity() {
    private val axes = intArrayOf(0, 1, 11, 12, 13, 14, 15, 16, 17, 18)

    override fun dispatchGenericMotionEvent(event: MotionEvent): Boolean {
        if (!event.isFromSource(InputDevice.SOURCE_JOYSTICK)) {
            return super.dispatchGenericMotionEvent(event)
        }
        val device = event.device
        val declared = axes.filter { device?.getMotionRange(it, event.source) != null }
        try {
            for (axis in declared.ifEmpty { axes.toList() }) {
                onPadAxis(event.deviceId, axis, event.getAxisValue(axis))
            }
        } catch (e: UnsatisfiedLinkError) {
            return super.dispatchGenericMotionEvent(event)
        }
        return true
    }

    private external fun onPadAxis(deviceId: Int, axis: Int, value: Float)
}
