package pers.zhc.android.hamlog

import android.content.Context
import android.util.AttributeSet
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import androidx.appcompat.widget.AppCompatEditText

/**
 * 只接受物理键盘输入、拒绝软键盘（IME）的输入框。
 *
 * 用于外接蓝牙键盘场景：
 * - [onCheckIsTextEditor] 返回 false，InputMethodManager 不会为它弹出软键盘；
 * - [onCreateInputConnection] 返回 null，IME 无法建立连接（也就不会有组词/preedit）。
 *
 * 物理键盘的按键走 View 的 onKeyDown 分发，与 IME 无关，因此打字不受影响。
 */
class NoImeEditText : AppCompatEditText {
    constructor(context: Context) : super(context)
    constructor(context: Context, attrs: AttributeSet?) : super(context, attrs)
    constructor(context: Context, attrs: AttributeSet?, defStyleAttr: Int) : super(context, attrs, defStyleAttr)

    override fun onCheckIsTextEditor(): Boolean = false

    override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection? = null
}
