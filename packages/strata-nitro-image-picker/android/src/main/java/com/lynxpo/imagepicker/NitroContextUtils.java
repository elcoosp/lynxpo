package com.lynxpo.imagepicker;

import android.app.Activity;
import android.content.Context;
import android.content.ContextWrapper;

/** Unwraps a Lynx/RN context to its hosting Activity, if any. */
public final class NitroContextUtils {
  private NitroContextUtils() {}

  public static Activity unwrap(Context context) {
    Context current = context;
    while (current instanceof ContextWrapper && !(current instanceof Activity)) {
      current = ((ContextWrapper) current).getBaseContext();
    }
    return current instanceof Activity ? (Activity) current : null;
  }
}
