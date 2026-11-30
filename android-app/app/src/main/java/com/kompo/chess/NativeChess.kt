package com.kompo.chess

object NativeChess {
    init {
        System.loadLibrary("kompo_android")
    }

    external fun newGame()
    external fun newGameFen(fen: String)
    external fun fen(): String
    external fun legalMoves(): String
    external fun makeMove(uci: String): Boolean
    external fun aiMove(depth: Int): String
    external fun undo()
    external fun status(): String
    external fun analyze(depth: Int): String
}
