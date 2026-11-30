package com.kompo.chess

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.view.MotionEvent
import android.view.View

class BoardView(context: Context) : View(context) {

    var fen: String = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR"
    var selected: Int = -1
    var targets: Set<Int> = emptySet()
    var onTap: ((Int) -> Unit)? = null

    private val lightPaint = Paint().apply { color = Color.rgb(240, 217, 181) }
    private val darkPaint = Paint().apply { color = Color.rgb(181, 136, 99) }
    private val selectedPaint = Paint().apply { color = Color.argb(110, 220, 200, 40) }
    private val targetPaint = Paint().apply { color = Color.argb(110, 40, 160, 40) }
    private val whitePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textAlign = Paint.Align.CENTER
    }
    private val blackPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.rgb(20, 20, 20)
        textAlign = Paint.Align.CENTER
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
        val size = minOf(measuredWidth, measuredHeight).coerceAtLeast(200)
        setMeasuredDimension(size, size)
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        val cell = w / 8f
        whitePaint.textSize = cell * 0.8f
        blackPaint.textSize = cell * 0.8f
    }

    override fun onDraw(canvas: Canvas) {
        val cell = width / 8f
        var rank = 7
        for (row in fen.substringBefore(" ").split("/")) {
            var file = 0
            for (ch in row) {
                if (ch.isDigit()) {
                    repeat(ch - '0') {
                        drawSquare(canvas, rank, file, cell)
                        file++
                    }
                } else {
                    drawSquare(canvas, rank, file, cell)
                    val (glyph, paint) = glyphOf(ch)
                    if (glyph.isNotEmpty()) {
                        canvas.drawText(
                            glyph,
                            file * cell + cell / 2f,
                            (7 - rank) * cell + cell * 0.82f,
                            paint
                        )
                    }
                    file++
                }
            }
            rank--
        }
    }

    private fun drawSquare(canvas: Canvas, rank: Int, file: Int, cell: Float) {
        val sq = rank * 8 + file
        val left = file * cell
        val top = (7 - rank) * cell
        val base = if ((rank + file) % 2 == 0) lightPaint else darkPaint
        canvas.drawRect(left, top, left + cell, top + cell, base)
        if (sq == selected) {
            canvas.drawRect(left, top, left + cell, top + cell, selectedPaint)
        }
        if (sq in targets) {
            canvas.drawRect(left, top, left + cell, top + cell, targetPaint)
        }
    }

    private fun glyphOf(ch: Char): Pair<String, Paint> = when (ch) {
        'P' -> "♙" to whitePaint
        'N' -> "♘" to whitePaint
        'B' -> "♗" to whitePaint
        'R' -> "♖" to whitePaint
        'Q' -> "♕" to whitePaint
        'K' -> "♔" to whitePaint
        'p' -> "♟" to blackPaint
        'n' -> "♞" to blackPaint
        'b' -> "♝" to blackPaint
        'r' -> "♜" to blackPaint
        'q' -> "♛" to blackPaint
        'k' -> "♚" to blackPaint
        else -> "" to whitePaint
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (event.action == MotionEvent.ACTION_UP) {
            val cell = width / 8f
            val file = (event.x / cell).toInt().coerceIn(0, 7)
            val row = (event.y / cell).toInt().coerceIn(0, 7)
            onTap?.invoke((7 - row) * 8 + file)
            performClick()
            return true
        }
        return true
    }

    override fun performClick(): Boolean {
        super.performClick()
        return true
    }
}
