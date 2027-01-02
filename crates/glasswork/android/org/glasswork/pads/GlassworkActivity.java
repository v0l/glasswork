package org.glasswork.pads;

import android.app.NativeActivity;
import android.util.Log;
import android.view.InputDevice;
import android.view.MotionEvent;

public class GlassworkActivity extends NativeActivity {
    private static final int[] AXES = {0, 1, 11, 12, 13, 14, 15, 16, 17, 18};

    @Override
    public boolean dispatchGenericMotionEvent(MotionEvent event) {
        Log.i("GlassworkActivity", "generic motion source=" + event.getSource() + " action=" + event.getAction());
        return dispatchPadMotion(event) || super.dispatchGenericMotionEvent(event);
    }

    @Override
    public boolean dispatchTouchEvent(MotionEvent event) {
        return dispatchPadMotion(event) || super.dispatchTouchEvent(event);
    }

    private boolean dispatchPadMotion(MotionEvent event) {
        if ((event.getSource() & InputDevice.SOURCE_JOYSTICK) != 0) {
            int deviceId = event.getDeviceId();
            for (int axis : AXES) {
                onPadAxis(deviceId, axis, event.getAxisValue(axis));
            }
            return true;
        }
        return false;
    }

    private native void onPadAxis(int deviceId, int axis, float value);
}
