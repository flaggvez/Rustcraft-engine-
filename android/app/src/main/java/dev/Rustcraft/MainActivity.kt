package dev.rustcraft

import android.app.Activity
import android.os.Bundle
import android.graphics.Color
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val status = runCatching { RustEngine.status() }
            .getOrElse { "Biblioteca Rust ainda não instalada. Compile conforme README." }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(32, 64, 32, 32)
            setBackgroundColor(Color.rgb(20, 25, 32))
        }
        val title = TextView(this).apply {
            text = "RUSTCRAFT ENGINE"
            textSize = 25f
            setTextColor(Color.WHITE)
        }
        val info = TextView(this).apply {
            text = "\n$status\n\n0.2.0 — Voxel renderer foundation\n\nPróximo passo: conectar a Surface Android ao wgpu para exibir o mundo 3D."
            textSize = 16f
            setTextColor(Color.LTGRAY)
        }
        root.addView(title)
        root.addView(info)
        setContentView(root)
    }
}

object RustEngine {
    init { System.loadLibrary("rustcraft_core") }
    external fun status(): String
}
