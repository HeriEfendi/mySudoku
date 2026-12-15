#!/usr/bin/env bash
set -euo pipefail

ANDROID_RES_DIR="src-tauri/gen/android/app/src/main/res"
MAIN_ACTIVITY="src-tauri/gen/android/app/src/main/java/com/mysudoku/desktop/MainActivity.kt"

if [[ ! -d "$ANDROID_RES_DIR" ]]; then
  echo "Android project not initialized at src-tauri/gen/android" >&2
  exit 1
fi

cp -r src-tauri/icons/android/. "$ANDROID_RES_DIR/"

mkdir -p "$(dirname "$MAIN_ACTIVITY")"
cat > "$MAIN_ACTIVITY" <<'EOF'
package com.mysudoku.desktop

import android.os.Bundle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    hideSystemBars()
  }

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    if (hasFocus) {
      hideSystemBars()
    }
  }

  private fun hideSystemBars() {
    val controller = WindowCompat.getInsetsController(window, window.decorView)
    controller.systemBarsBehavior =
      WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    controller.hide(WindowInsetsCompat.Type.systemBars())
  }
}
EOF
