package pers.zhc.android.hamlog

import android.view.LayoutInflater
import android.view.ViewGroup
import androidx.recyclerview.widget.RecyclerView
import pers.zhc.android.hamlog.databinding.ItemLogBinding
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone

class LogAdapter(
    private val items: List<Qso>,
    private val onItemLongClick: (Int) -> Unit
) : RecyclerView.Adapter<LogAdapter.Holder>() {

    private val utcFormat = SimpleDateFormat("HH:mm:ss", Locale.US).apply {
        timeZone = TimeZone.getTimeZone("UTC")
    }

    class Holder(val binding: ItemLogBinding) : RecyclerView.ViewHolder(binding.root)

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): Holder {
        val binding = ItemLogBinding.inflate(LayoutInflater.from(parent.context), parent, false)
        return Holder(binding)
    }

    override fun getItemCount(): Int = items.size

    override fun onBindViewHolder(holder: Holder, position: Int) {
        val qso = items[position]
        holder.binding.seqText.text = String.format(Locale.US, "%03d", position + 1)
        holder.binding.timeText.text = utcFormat.format(Date(qso.utcEpoch))
        holder.binding.callsignText.text = qso.callsign
        holder.binding.exchangeText.text = qso.exchange

        holder.binding.root.setOnLongClickListener {
            val pos = holder.bindingAdapterPosition
            if (pos != RecyclerView.NO_POSITION) onItemLongClick(pos)
            true
        }
    }
}
