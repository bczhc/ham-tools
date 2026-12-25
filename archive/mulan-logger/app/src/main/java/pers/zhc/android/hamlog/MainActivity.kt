package pers.zhc.android.hamlog

import android.os.Bundle
import android.text.Editable
import android.text.TextWatcher
import android.view.KeyEvent
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.recyclerview.widget.DividerItemDecoration
import androidx.recyclerview.widget.LinearLayoutManager
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import pers.zhc.android.hamlog.databinding.ActivityMainBinding
import java.util.Locale

class MainActivity : AppCompatActivity() {

    private lateinit var binding: ActivityMainBinding
    private lateinit var adapter: LogAdapter
    private val entries = mutableListOf<Qso>()

    // 防止 TextWatcher 里把文本改成大写后再次触发自身
    private var uppercasing = false
    private var callsignWorked = false
    private var callsignFocused = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)

        // 全面屏：处理状态栏/导航栏/挖孔摄像头的 insets，避免内容被遮挡
        ViewCompat.setOnApplyWindowInsetsListener(binding.root) { v, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
            )
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            insets
        }

        adapter = LogAdapter(entries) { position -> confirmDelete(position) }
        binding.logList.layoutManager = LinearLayoutManager(this)
        binding.logList.adapter = adapter
        val divider = ContextCompat.getDrawable(this, R.drawable.list_divider)!!
        binding.logList.addItemDecoration(
            DividerItemDecoration(this, DividerItemDecoration.VERTICAL).apply {
                setDrawable(divider)
            }
        )

        entries.addAll(Database.queryAll())
        adapter.notifyDataSetChanged()
        scrollToBottom()

        // 呼号：小写自动转大写 + 已通联标红
        binding.callsignInput.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) {
                if (uppercasing) return
                val raw = s?.toString() ?: ""
                val upper = raw.uppercase()
                if (raw != upper) {
                    uppercasing = true
                    s?.replace(0, s.length, upper)
                    uppercasing = false
                }
                callsignWorked = upper.isNotBlank() && Database.callsignWorked(upper)
                updateCallsignVisual()
            }
        })

        binding.callsignInput.setOnSubmit { submit() }
        binding.exchangeInput.setOnSubmit { submit() }

        // 焦点高亮（软键盘已被 NoImeEditText 屏蔽）
        binding.callsignInput.setOnFocusChangeListener { _, hasFocus ->
            callsignFocused = hasFocus
            updateCallsignVisual()
        }
        binding.exchangeInput.setOnFocusChangeListener { _, hasFocus ->
            binding.exchangeInput.setBackgroundResource(
                if (hasFocus) R.drawable.bg_input_focused else R.drawable.bg_input
            )
        }

        binding.callsignInput.requestFocus()
    }

    private fun updateCallsignVisual() {
        val (background, textColor) = when {
            callsignWorked -> R.drawable.bg_input_worked to R.color.input_text_worked
            callsignFocused -> R.drawable.bg_input_focused to R.color.input_text
            else -> R.drawable.bg_input to R.color.input_text
        }
        binding.callsignInput.setBackgroundResource(background)
        binding.callsignInput.setTextColor(ContextCompat.getColor(this, textColor))
    }

    private fun submit() {
        val callsign = binding.callsignInput.text.toString().trim().uppercase()
        val exchange = binding.exchangeInput.text.toString().trim()
        if (callsign.isEmpty()) return

        val now = System.currentTimeMillis()
        val id = Database.insert(now, callsign, exchange)
        entries.add(Qso(id, now, callsign, exchange))
        adapter.notifyItemInserted(entries.size - 1)
        scrollToBottom()

        binding.callsignInput.setText("")
        binding.exchangeInput.setText("")
        binding.callsignInput.requestFocus()
    }

    private fun scrollToBottom() {
        if (entries.isEmpty()) return
        binding.logList.post { binding.logList.scrollToPosition(entries.size - 1) }
    }

    private fun confirmDelete(position: Int) {
        if (position < 0 || position >= entries.size) return
        val qso = entries[position]
        val seq = String.format(Locale.US, "%03d", position + 1)
        MaterialAlertDialogBuilder(this)
            .setTitle("删除记录")
            .setMessage("确定删除第 $seq 条记录吗？\n\n呼号：${qso.callsign}\n交换：${qso.exchange}")
            .setPositiveButton("删除") { _, _ ->
                Database.delete(qso.id)
                entries.removeAt(position)
                adapter.notifyDataSetChanged()
            }
            .setNegativeButton("取消", null)
            .show()
    }

    private fun EditText.setOnSubmit(onSubmit: () -> Unit) {
        // 软键盘的完成键
        setOnEditorActionListener { _, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_DONE || actionId == EditorInfo.IME_ACTION_SEND) {
                onSubmit()
                true
            } else {
                false
            }
        }
        // 外接蓝牙键盘的回车键
        setOnKeyListener { _, keyCode, event ->
            if (keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_UP) {
                onSubmit()
                true
            } else {
                false
            }
        }
    }
}
