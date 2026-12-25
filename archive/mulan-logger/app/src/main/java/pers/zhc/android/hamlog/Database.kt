package pers.zhc.android.hamlog

import android.content.ContentValues
import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper

data class Qso(val id: Long, val utcEpoch: Long, val callsign: String, val exchange: String)

object Database {
    private const val DB_NAME = "qso_log.db"
    private const val DB_VERSION = 1

    private lateinit var helper: SQLiteOpenHelper

    fun init(context: Context) {
        if (::helper.isInitialized) return
        helper = object : SQLiteOpenHelper(context.applicationContext, DB_NAME, null, DB_VERSION) {
            override fun onCreate(db: SQLiteDatabase) {
                db.execSQL(
                    """
                    CREATE TABLE qso (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        utc_epoch INTEGER NOT NULL,
                        callsign TEXT NOT NULL,
                        exchange TEXT
                    )
                    """.trimIndent()
                )
                db.execSQL("CREATE INDEX idx_qso_callsign ON qso(callsign)")
            }

            override fun onUpgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) {
                // 目前没有迁移需求
            }
        }
    }

    private fun db(): SQLiteDatabase = helper.writableDatabase

    fun insert(utcEpoch: Long, callsign: String, exchange: String): Long {
        val values = ContentValues().apply {
            put("utc_epoch", utcEpoch)
            put("callsign", callsign)
            put("exchange", exchange)
        }
        return db().insert("qso", null, values)
    }

    fun queryAll(): List<Qso> {
        val result = mutableListOf<Qso>()
        val cursor = db().query("qso", null, null, null, null, null, "id ASC")
        while (cursor.moveToNext()) {
            result.add(
                Qso(
                    id = cursor.getLong(cursor.getColumnIndexOrThrow("id")),
                    utcEpoch = cursor.getLong(cursor.getColumnIndexOrThrow("utc_epoch")),
                    callsign = cursor.getString(cursor.getColumnIndexOrThrow("callsign")),
                    exchange = cursor.getString(cursor.getColumnIndexOrThrow("exchange")) ?: ""
                )
            )
        }
        cursor.close()
        return result
    }

    fun delete(id: Long) {
        db().delete("qso", "id = ?", arrayOf(id.toString()))
    }

    fun callsignWorked(callsign: String): Boolean {
        val cursor = db().query(
            "qso",
            arrayOf("id"),
            "callsign = ? COLLATE NOCASE",
            arrayOf(callsign),
            null,
            null,
            null,
            "1"
        )
        val worked = cursor.moveToFirst()
        cursor.close()
        return worked
    }
}
