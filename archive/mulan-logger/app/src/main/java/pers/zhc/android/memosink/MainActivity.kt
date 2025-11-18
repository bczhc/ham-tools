package pers.zhc.android.memosink

import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import com.google.android.material.appbar.MaterialToolbar
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import java.text.SimpleDateFormat
import java.util.*

class MainActivity : AppCompatActivity() {

    private var selectedDate: String? = null
    private var selectedTime: String? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val selectDateButton = findViewById<Button>(R.id.selectDateButton)
        val selectTimeButton = findViewById<Button>(R.id.selectTimeButton)
        val feedbackTextView = findViewById<TextView>(R.id.feedbackTextView)
        val recordButton = findViewById<Button>(R.id.recordButton)
        val inputEditText = findViewById<EditText>(R.id.inputEditText)
        val toolbar = findViewById<MaterialToolbar>(R.id.tool_bar)
        toolbar.setOnMenuItemClickListener {
            when (it.itemId) {
                R.id.menu_copy_timestamps -> {
                    copyToClipboard(App.context, "timestamps", Database.queryAllTimestamps().joinToString("\n"))
                    Toast.makeText(this, "复制成功", Toast.LENGTH_SHORT)
                }

                R.id.show_timestamps -> {
                    val timestamps = Database.queryAllTimestamps()
                        .map { SimpleDateFormat("yyyy-MM-dd HH:mm", Locale.getDefault()).format(Date(it)) }
                        .joinToString("\n")
                    MaterialAlertDialogBuilder(this)
                        .setTitle("所有记录时间")
                        .setMessage(timestamps)
                        .setPositiveButton("确定", null)
                        .show()
                }

                else -> {}
            }
            true
        }

        updateEntryCountTV()

        val calendar = Calendar.getInstance()

        // 隐藏反馈 TextView，直到日期和时间都选中
        feedbackTextView.text = ""
        feedbackTextView.visibility = TextView.INVISIBLE

        // 日期选择按钮逻辑
        selectDateButton.setOnClickListener {
            val year = calendar.get(Calendar.YEAR)
            val month = calendar.get(Calendar.MONTH)
            val day = calendar.get(Calendar.DAY_OF_MONTH)

            DatePickerDialog(this, { _, selectedYear, selectedMonth, selectedDay ->
                selectedDate = String.format(
                    Locale.getDefault(),
                    "%04d-%02d-%02d",
                    selectedYear,
                    selectedMonth + 1,
                    selectedDay
                )
                updateFeedback(feedbackTextView)
            }, year, month, day).show()
        }

        // 时间选择按钮逻辑
        selectTimeButton.setOnClickListener {
            val hour = calendar.get(Calendar.HOUR_OF_DAY)
            val minute = calendar.get(Calendar.MINUTE)

            TimePickerDialog(this, { _, selectedHour, selectedMinute ->
                selectedTime = String.format(
                    Locale.getDefault(),
                    "%02d:%02d",
                    selectedHour,
                    selectedMinute
                )
                updateFeedback(feedbackTextView)
            }, hour, minute, true).show() // true 表示 24 小时制
        }

        // 记录按钮逻辑
        recordButton.setOnClickListener {
            if (selectedDate != null && selectedTime != null) {
                // 拼接日期和时间，解析为时间戳
                val dateTimeString = "$selectedDate $selectedTime"
                val dateFormat = SimpleDateFormat("yyyy-MM-dd HH:mm", Locale.getDefault())
                try {
                    val date = dateFormat.parse(dateTimeString)
                    val timestamp = date?.time ?: 0L

                    // 显示记录信息
                    val userNote = inputEditText.text.toString()

                    // 弹出确认框
                    AlertDialog.Builder(this).apply {
                        setTitle("确认记录")
                        setMessage("确定记录以下内容吗？\n时间戳: $timestamp\n备注: $userNote")
                        setPositiveButton("确认") { _, _ ->
                            // 打开数据库并插入数据
                            Database.addRecord(timestamp, userNote)
                            Toast.makeText(this@MainActivity, "记录已保存", Toast.LENGTH_SHORT).show()
                            inputEditText.setText("")
                            updateEntryCountTV()
                        }
                        setNegativeButton("取消", null)
                        create()
                        show()
                    }
                } catch (e: Exception) {
                    Toast.makeText(this, "时间解析失败", Toast.LENGTH_SHORT).show()
                }
            } else {
                Toast.makeText(this, "请先选择日期和时间", Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun updateEntryCountTV() {
        val entryCountTextView = findViewById<TextView>(R.id.entryCountTextView)
        entryCountTextView.text = "数据库条目数：${Database.queryCount()}"
    }

    // 更新反馈内容
    private fun updateFeedback(feedbackTextView: TextView) {
        if (selectedDate != null && selectedTime != null) {
            feedbackTextView.text = "已选择: $selectedDate $selectedTime"
            feedbackTextView.visibility = TextView.VISIBLE
        }
    }

    companion object {
        fun copyToClipboard(context: Context, label: String, text: String) {
            val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
            val clip = ClipData.newPlainText(label, text)
            clipboard.setPrimaryClip(clip)
        }
    }
}
