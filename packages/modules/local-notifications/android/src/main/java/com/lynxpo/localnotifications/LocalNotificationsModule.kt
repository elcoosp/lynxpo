// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynxpo.localnotifications

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import com.lynx.jsbridge.LynxMethod
import com.lynx.jsbridge.LynxNativeModule
import com.lynx.tasm.behavior.LynxContext
import com.lynx.jsbridge.Arguments
import com.lynx.react.bridge.WritableMap
import com.strata.localnotifications.generated.LocalNotificationsModuleSpec
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.UUID
import org.json.JSONObject

/**
 * Kotlin shim for the local-notifications module (integration
 * tranche, M8 module authored without a legacy twin). Scheduling
 * talks to `NotificationManager` directly: the request arrives as
 * a JSON string (bridge shape from the facade); a future trigger
 * date (`triggerDate`/`fireDate`/`date`, ISO 8601) goes through an
 * inexact `AlarmManager` alarm delivered to a dynamically
 * registered receiver, otherwise the notification posts
 * immediately. Launcher badges have no Android API, so badge reads
 * report 0 and sets report false.
 */
@LynxNativeModule(name = "LocalNotificationsModule")
class LocalNotificationsModule(context: LynxContext) : LocalNotificationsModuleSpec(context) {

  private val alarmReceiver =
    object : BroadcastReceiver() {
      override fun onReceive(receiversContext: Context, intent: Intent) {
        val identifier = intent.getStringExtra(EXTRA_IDENTIFIER) ?: return
        val notification =
          buildNotification(
            receiversContext,
            intent.getStringExtra(EXTRA_TITLE) ?: "",
            intent.getStringExtra(EXTRA_BODY) ?: "")
        notificationManager(receiversContext)?.notify(identifier, identifier.hashCode(), notification)
      }
    }

  init {
    ensureChannel()
    val filter = IntentFilter(ACTION_ALARM)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      mContext.registerReceiver(alarmReceiver, filter, Context.RECEIVER_EXPORTED)
    } else {
      @Suppress("UnspecifiedRegisterReceiverFlag")
      mContext.registerReceiver(alarmReceiver, filter)
    }
  }

  @LynxMethod
  override fun scheduleNotificationAsync(request: String): Any {
    val parsed = parseRequest(request)
    val date = parsed.date
    if (date != null && date.time > System.currentTimeMillis()) {
      val intent =
        Intent(ACTION_ALARM).apply {
          setPackage(mContext.packageName)
          putExtra(EXTRA_IDENTIFIER, parsed.identifier)
          putExtra(EXTRA_TITLE, parsed.title)
          putExtra(EXTRA_BODY, parsed.body)
        }
      val pendingIntent =
        PendingIntent.getBroadcast(
          mContext,
          parsed.identifier.hashCode(),
          intent,
          PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
      val alarmManager = mContext.getSystemService(Context.ALARM_SERVICE) as? AlarmManager
      alarmManager?.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, date.time, pendingIntent)
    } else {
      val notification = buildNotification(mContext, parsed.title, parsed.body)
      notificationManager(mContext)?.notify(parsed.identifier, parsed.identifier.hashCode(), notification)
    }
    return parsed.identifier
  }

  @LynxMethod
  override fun cancelScheduledNotificationAsync(identifier: String): Any? {
    val intent = Intent(ACTION_ALARM).setPackage(mContext.packageName)
    val pendingIntent =
      PendingIntent.getBroadcast(
        mContext,
        identifier.hashCode(),
        intent,
        PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE)
    if (pendingIntent != null) {
      val alarmManager = mContext.getSystemService(Context.ALARM_SERVICE) as? AlarmManager
      alarmManager?.cancel(pendingIntent)
      pendingIntent.cancel()
    }
    notificationManager(mContext)?.cancel(identifier, identifier.hashCode())
    return null
  }

  @LynxMethod
  override fun cancelAllScheduledNotificationsAsync(): Any? {
    notificationManager(mContext)?.cancelAll()
    return null
  }

  @LynxMethod
  override fun getAllScheduledNotificationsAsync(): Any {
    val array = Arguments.createArray()
    val manager = notificationManager(mContext)
    for (posted in manager?.activeNotifications ?: emptyArray()) {
      val entry = Arguments.createMap()
      entry.putString("identifier", posted.tag ?: "")
      entry.putString("title", posted.notification.extras.getCharSequence(Notification.EXTRA_TITLE)?.toString() ?: "")
      entry.putString("body", posted.notification.extras.getCharSequence(Notification.EXTRA_TEXT)?.toString() ?: "")
      array.pushMap(entry)
    }
    return array
  }

  @LynxMethod
  override fun getNextTriggerDateAsync(trigger: String): Any? {
    // A parseable ISO 8601 trigger date is its own next fire date;
    // anything else has no computable next date yet.
    return if (parseDate(trigger) != null) trigger else null
  }

  @LynxMethod
  override fun getBadgeCountAsync(): Any = 0

  @LynxMethod
  override fun setBadgeCountAsync(count: Double): Any = false

  private data class ParsedRequest(
    val identifier: String,
    val title: String,
    val body: String,
    val date: Date?)

  private fun parseRequest(request: String): ParsedRequest {
    var identifier = UUID.randomUUID().toString()
    var title = ""
    var body = ""
    var date: Date? = null
    try {
      val json = JSONObject(request)
      identifier =
        json.optString("identifier", json.optString("id", identifier))
      title = json.optString("title", "")
      body = json.optString("body", json.optString("message", ""))
      val dateString =
        listOf("triggerDate", "fireDate", "date")
          .firstNotNullOfOrNull { key -> json.optString(key).takeIf { it.isNotEmpty() } }
      if (dateString != null) {
        date = parseDate(dateString)
      }
    } catch (e: Exception) {
    }
    return ParsedRequest(identifier, title, body, date)
  }

  private fun parseDate(value: String): Date? {
    val patterns =
      listOf(
        "yyyy-MM-dd'T'HH:mm:ss.SSSXXX",
        "yyyy-MM-dd'T'HH:mm:ssXXX",
        "yyyy-MM-dd'T'HH:mm:ss.SSS'Z'",
        "yyyy-MM-dd'T'HH:mm:ss'Z'")
    for (pattern in patterns) {
      try {
        return SimpleDateFormat(pattern, Locale.US).parse(value)
      } catch (e: Exception) {
      }
    }
    return null
  }

  private fun notificationManager(context: Context): NotificationManager? =
    context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager

  private fun ensureChannel() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val manager = notificationManager(mContext) ?: return
    if (manager.getNotificationChannel(CHANNEL_ID) == null) {
      manager.createNotificationChannel(
        NotificationChannel(CHANNEL_ID, "Local Notifications", NotificationManager.IMPORTANCE_DEFAULT))
    }
  }

  private fun buildNotification(context: Context, title: String, body: String): Notification {
    val builder =
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
        Notification.Builder(context, CHANNEL_ID)
      } else {
        @Suppress("DEPRECATION")
        Notification.Builder(context)
      }
    return builder
      .setSmallIcon(android.R.drawable.ic_dialog_info)
      .setContentTitle(title)
      .setContentText(body)
      .setAutoCancel(true)
      .build()
  }

  companion object {
    private const val CHANNEL_ID = "strata_local_notifications"
    private const val ACTION_ALARM = "com.strata.localnotifications.ALARM"
    private const val EXTRA_IDENTIFIER = "identifier"
    private const val EXTRA_TITLE = "title"
    private const val EXTRA_BODY = "body"
  }
}
