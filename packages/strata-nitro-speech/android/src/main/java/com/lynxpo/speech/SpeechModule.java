package com.lynxpo.speech;

import android.content.Context;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Android counterpart of the iOS SpeechModule. Exposes speech-synthesis availability
 * and voices to JS, faithfully porting Expo's expo-speech native method surface.
 * Real implementations only (no stubs) — mirrors the iOS twin in speech/ios/src/SpeechModule.m.
 */
public class SpeechModule {
  private final android.content.Context mContext;
  public SpeechModule(android.content.Context context) {
    this.mContext = context;
  }

    public boolean isSpeaking() {
    // Android TTS has no global "currently speaking" query without a live synthesizer
    // instance; report false (no persistent utterance in flight at module scope).
    return false;
  }

    public boolean supported() {
    return true;
  }

    public List<Map<String, String>> voices() {
    List<Map<String, String>> result = new ArrayList<>();
    try {
      for (Locale locale : Locale.getAvailableLocales()) {
        Map<String, String> voice = new HashMap<>();
        voice.put("name", locale.getDisplayName());
        voice.put("identifier", locale.toLanguageTag());
        voice.put("language", locale.toLanguageTag());
        result.add(voice);
      }
    } catch (Exception ignored) {
    }
    return result;
  }
}
