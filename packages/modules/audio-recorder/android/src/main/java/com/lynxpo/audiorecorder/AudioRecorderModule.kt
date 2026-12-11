// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.audiorecorder

import android.Manifest
import android.content.pm.PackageManager
import android.media.MediaRecorder
import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.lynx.jsbridge.Arguments
import com.lynx.react.bridge.WritableMap
import com.strata.audiorecorder.generated.AudioRecorderModuleSpec
import java.io.File
import java.util.UUID

/**
 * Kotlin shim for the audio-recorder module (integration tranche,
 * M8 module authored without a legacy twin). Interim MediaRecorder
 * implementation: AAC recording to a cache file, pause/resume via
 * the recorder, stop returning the file path. Permission readback
 * reflects `RECORD_AUDIO` (requesting needs an Activity, which the
 * bridge context does not provide, so the request returns the
 * current snapshot).
 */
@LynxNativeModule(name = "AudioRecorderModule")
class AudioRecorderModule(context: LynxContext) : AudioRecorderModuleSpec(context) {

  private var recorder: MediaRecorder? = null
  private var recordingFile: File? = null

  @LynxMethod
  override fun isAvailableAsync(): Any = true

  @LynxMethod
  override fun getPermissionsAsync(): Any = permissionSnapshot()

  @LynxMethod
  override fun requestPermissionsAsync(): Any = permissionSnapshot()

  @LynxMethod
  override fun startRecordingAsync(options: String): Any? {
    try {
      val mediaRecorder = MediaRecorder()
      mediaRecorder.setAudioSource(MediaRecorder.AudioSource.MIC)
      mediaRecorder.setOutputFormat(MediaRecorder.OutputFormat.MPEG_4)
      mediaRecorder.setAudioEncoder(MediaRecorder.AudioEncoder.AAC)
      val file = File(mContext.cacheDir, "strata-recording-${UUID.randomUUID()}.m4a")
      mediaRecorder.setOutputFile(file.absolutePath)
      mediaRecorder.prepare()
      mediaRecorder.start()
      recorder = mediaRecorder
      recordingFile = file
    } catch (e: Exception) {
      recorder = null
    }
    return null
  }

  @LynxMethod
  override fun pauseRecordingAsync(): Any? {
    try {
      recorder?.pause()
    } catch (e: Exception) {
    }
    return null
  }

  @LynxMethod
  override fun resumeRecordingAsync(): Any? {
    try {
      recorder?.start()
    } catch (e: Exception) {
    }
    return null
  }

  @LynxMethod
  override fun stopRecordingAsync(): Any {
    try {
      recorder?.stop()
    } catch (e: Exception) {
    }
    try {
      recorder?.release()
    } catch (e: Exception) {
    }
    val path = recordingFile?.absolutePath ?: ""
    recorder = null
    return path
  }

  @LynxMethod
  override fun getStatusAsync(): Any =
    Arguments.createMap().apply {
      putBoolean("isRecording", recorder != null)
      putString("url", recordingFile?.absolutePath ?: "")
      putString("status", if (recorder == null) "idle" else "recording")
    }

  private fun permissionSnapshot(): WritableMap {
    val granted =
      mContext.checkSelfPermission(Manifest.permission.RECORD_AUDIO) ==
        PackageManager.PERMISSION_GRANTED
    return Arguments.createMap().apply {
      putString("status", if (granted) "granted" else "undetermined")
      putBoolean("granted", granted)
      putBoolean("canAskAgain", !granted)
    }
  }
}
