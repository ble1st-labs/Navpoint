package dev.navpoint.prototype;

import android.os.Bundle;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("navpoint");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        preferSixtyHz();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            preferSixtyHz();
            hideSystemUi();
        }
    }

    private void preferSixtyHz() {
        WindowManager.LayoutParams params = getWindow().getAttributes();
        if (params.preferredRefreshRate != 60.0f) {
            params.preferredRefreshRate = 60.0f;
            getWindow().setAttributes(params);
        }
    }

    private void hideSystemUi() {
        getWindow().setDecorFitsSystemWindows(false);
        getWindow().getInsetsController().hide(WindowInsets.Type.systemBars());
        getWindow().getInsetsController().setSystemBarsBehavior(
                WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        );
    }
}
