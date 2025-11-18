package pers.zhc.android.memosink

import android.database.sqlite.SQLiteDatabase
import java.io.File

object Database {
    // Lazy 初始化数据库
    private val dbPath by lazy {
        File(App.context.filesDir, "db")
    }

    // 初始化块，创建表（如果不存在）
    private fun initDatabase(db: SQLiteDatabase) {
        db.execSQL(
            """
                CREATE TABLE IF NOT EXISTS record (
                    timestamp INTEGER NOT NULL PRIMARY KEY,
                    comment TEXT
                )
                """.trimIndent()
        )
    }

    // New function to get all timestamps
    fun queryAllTimestamps(): List<Long> {
        val db = openDatabase()!!
        val cursor = db.rawQuery("SELECT timestamp FROM record", null)
        val timestamps = mutableListOf<Long>()
        while (cursor.moveToNext()) {
            timestamps.add(cursor.getLong(0))
        }
        cursor.close()
        db.close()
        return timestamps
    }

    private fun openDatabase(): SQLiteDatabase? {
        val database = SQLiteDatabase.openOrCreateDatabase(dbPath, null).also {
            initDatabase(it)
        }
        return database
    }

    // 插入记录的方法
    fun addRecord(timestamp: Long, comment: String) {
        val db = openDatabase()!!
        db.execSQL(
            "INSERT INTO record (timestamp, comment) VALUES (?, ?)",
            arrayOf(timestamp, comment)
        )
        db.close()
    }

    fun queryCount(): Int {
        val db = openDatabase()!!
        val cursor = db.rawQuery("SELECT COUNT(*) FROM record", null)
        var count = 0
        if (cursor.moveToFirst()) {
            count = cursor.getInt(0)
        }
        cursor.close()
        db.close()
        return count
    }

}
