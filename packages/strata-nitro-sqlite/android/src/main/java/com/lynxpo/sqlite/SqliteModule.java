// Copyright 2026 The Lynxpo Authors. All rights reserved.
// Licensed under the Apache License Version 2.0 that can be found in the
// LICENSE file in the root directory of this source tree.
package com.lynx.explorer.modules;

import com.facebook.react.bridge.WritableArray;

import com.facebook.react.bridge.Arguments;

import com.facebook.react.bridge.WritableMap;

import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import java.util.HashMap;
import java.util.Map;

/**
 * Android counterpart of the iOS {@code SqliteModule}. Exposes a SQLite-style roundtrip to JS
 * via {@code NativeModules.SqliteModule}, faithfully porting the native method surface of
 * Expo's {@code expo-sqlite} (latest) module. Method names MUST match the iOS methodLookup
 * keys so the shared {@code @lynxpo/mods-sqlite} accessors resolve on both platforms.
 *
 * Uses an in-memory SQLite database so the showcase can run a real CREATE + INSERT + SELECT
 * roundtrip without touching device storage.
 */
public class SqliteModule {
  private final android.content.Context mContext;

  private SQLiteDatabase db;

  public SqliteModule(android.content.Context context) {
    this.mContext = context;
    db = SQLiteDatabase.openOrCreateDatabase(":memory:", null);
    db.execSQL("CREATE TABLE IF NOT EXISTS kv (id INTEGER PRIMARY KEY, value TEXT)");
  }

  public void openDatabase(String name) {
    // Already backed by an in-memory db; open is a no-op here.
  }

  public WritableArray execSync(String query) {
    WritableArray array = Arguments.createArray();
    if (db == null || query == null) return array;
    String upper = query.toUpperCase().trim();
    try {
      if (upper.startsWith("SELECT")) {
        Cursor c = db.rawQuery(query, null);
        while (c.moveToNext()) {
          WritableMap row = Arguments.createMap();
          for (int i = 0; i < c.getColumnCount(); i++) {
            String col = c.getColumnName(i);
            int type = c.getType(i);
            if (type == Cursor.FIELD_TYPE_INTEGER) {
              row.putInt(col, c.getInt(i));
            } else if (type == Cursor.FIELD_TYPE_FLOAT) {
              row.putDouble(col, c.getDouble(i));
            } else {
              row.putString(col, c.getString(i));
            }
          }
          array.pushMap(row);
        }
        c.close();
      } else if (upper.startsWith("INSERT")) {
        db.execSQL(query);
        // return the newly inserted row
        Cursor c = db.rawQuery("SELECT * FROM kv ORDER BY id DESC LIMIT 1", null);
        if (c.moveToFirst()) {
          WritableMap row = Arguments.createMap();
          for (int i = 0; i < c.getColumnCount(); i++) {
            String col = c.getColumnName(i);
            int type = c.getType(i);
            if (type == Cursor.FIELD_TYPE_INTEGER) {
              row.putInt(col, c.getInt(i));
            } else if (type == Cursor.FIELD_TYPE_FLOAT) {
              row.putDouble(col, c.getDouble(i));
            } else {
              row.putString(col, c.getString(i));
            }
          }
          array.pushMap(row);
        }
        c.close();
      } else {
        db.execSQL(query);
      }
    } catch (Exception e) {
      WritableMap err = Arguments.createMap();
      err.putString("error", e.getMessage());
      array.pushMap(err);
    }
    return array;
  }

  public WritableArray getAllSync(String query) {
    return execSync(query);
  }
}
