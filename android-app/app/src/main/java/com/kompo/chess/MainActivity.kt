package com.kompo.chess

import android.app.Activity
import android.app.AlertDialog
import android.os.Bundle
import android.view.Gravity
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.LinearLayout
import android.widget.Spinner
import android.widget.TextView

class MainActivity : Activity() {

    private var selected = -1
    private var targets = mutableSetOf<Int>()
    private var legalMoves: List<String> = emptyList()
    private var thinking = false

    private lateinit var boardView: BoardView
    private lateinit var statusText: TextView
    private lateinit var depthSpinner: Spinner

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        NativeChess.newGame()

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(24, 24, 24, 24)
        }

        statusText = TextView(this).apply {
            textSize = 16f
            setPadding(0, 8, 0, 8)
        }

        boardView = BoardView(this)
        boardView.onTap = { sq -> handleTap(sq) }

        depthSpinner = Spinner(this).apply {
            adapter = ArrayAdapter(
                this@MainActivity,
                android.R.layout.simple_spinner_dropdown_item,
                arrayOf("Mudah", "Sedang", "Sulit", "Master")
            )
            setSelection(1)
        }

        val newButton = Button(this).apply {
            text = "Baru"
            setOnClickListener {
                NativeChess.newGame()
                clearSelection()
                refresh()
            }
        }
        val undoButton = Button(this).apply {
            text = "Undo"
            setOnClickListener {
                NativeChess.undo()
                NativeChess.undo()
                clearSelection()
                refresh()
            }
        }
        val analyzeButton = Button(this).apply {
            text = "Analisis"
            setOnClickListener { showAnalysis() }
        }

        val controls = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
        }
        controls.addView(depthSpinner)
        controls.addView(newButton)
        controls.addView(undoButton)
        controls.addView(analyzeButton)

        root.addView(statusText)
        root.addView(
            boardView,
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f)
        )
        root.addView(controls)

        setContentView(root)
        refresh()
        maybeAiMove()
    }

    private fun clearSelection() {
        selected = -1
        targets.clear()
        boardView.selected = -1
        boardView.targets = emptySet()
    }

    private fun handleTap(sq: Int) {
        if (thinking) return
        val st = NativeChess.status()
        if (st.endsWith("_black")) return

        if (selected >= 0) {
            val uci = legalMoves.firstOrNull {
                fromOf(it) == selected && toOf(it) == sq
            }
            if (uci != null) {
                NativeChess.makeMove(uci)
                clearSelection()
                refresh()
                maybeAiMove()
                return
            }
        }

        targets.clear()
        selected = -1
        if (legalMoves.any { fromOf(it) == sq }) {
            selected = sq
            legalMoves.filter { fromOf(it) == sq }.forEach { targets = targets + toOf(it) }
        }
        boardView.selected = selected
        boardView.targets = targets
        boardView.invalidate()
    }

    private fun statusMessage(): String = when (NativeChess.status()) {
        "checkmate_white" -> "Skakmat! Putih menang."
        "checkmate_black" -> "Skakmat! Hitam menang."
        "stalemate" -> "Pat — remis."
        "draw_50" -> "Aturan 50 langkah — remis."
        "check_white" -> "Giliran Anda (Putih) — SKAK!"
        "check_black" -> "Hitam skak — AI berpikir..."
        "ok_white" -> "Giliran Anda (Putih). Ketuk bidak lalu kotak tujuan."
        else -> "AI berpikir..."
    }

    private fun refresh() {
        legalMoves = NativeChess.legalMoves().split(" ").filter { it.length >= 4 }
        boardView.fen = NativeChess.fen()
        statusText.text = statusMessage()
        boardView.invalidate()
    }

    private fun maybeAiMove() {
        val st = NativeChess.status()
        if (st != "ok_black" && st != "check_black") return
        thinking = true
        statusText.text = "AI berpikir..."
        Thread {
            NativeChess.aiMove(depthSpinner.selectedItemPosition + 1)
            thinking = false
            runOnUiThread {
                refresh()
                showResultIfNeeded()
            }
        }.start()
    }

    private fun showResultIfNeeded() {
        val st = NativeChess.status()
        if (st == "checkmate_white" || st == "checkmate_black" || st == "stalemate" || st == "draw_50") {
            AlertDialog.Builder(this)
                .setTitle("Permainan Selesai")
                .setMessage(statusMessage() + "\n\nBuka menu Analisis untuk laporan akurasi.")
                .setPositiveButton("OK", null)
                .show()
        }
    }

    private fun showAnalysis() {
        statusText.text = "Menganalisis partai..."
        val depth = depthSpinner.selectedItemPosition + 1
        Thread {
            val report = NativeChess.analyze(depth)
            runOnUiThread {
                statusText.text = statusMessage()
                AlertDialog.Builder(this)
                    .setTitle("Laporan Analisis")
                    .setMessage(report)
                    .setPositiveButton("OK", null)
                    .show()
            }
        }.start()
    }

    private fun fromOf(uci: String): Int = squareIndex(uci.substring(0, 2))

    private fun toOf(uci: String): Int = squareIndex(uci.substring(2, 4))

    private fun squareIndex(s: String): Int = (s[1] - '1') * 8 + (s[0] - 'a')
}
