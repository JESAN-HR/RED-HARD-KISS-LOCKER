package org.rhk.locker

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

internal data class Glass(val enabled: Boolean = true, val opacity: Int = 85) {
    fun alpha(sensitive: Boolean): Float =
        if (enabled && !sensitive) opacity.coerceIn(20, 100) / 100f else 1f
}

// Compose paints into the app's own opaque window. Never use an overlay or window alpha.
@Composable
internal fun GlassMenu(glass: Glass, sensitive: Boolean, save: (Glass) -> Unit) {
    var open by remember { mutableStateOf(false) }
    LaunchedEffect(sensitive) { if (sensitive) open = false }
    Box {
        val tint = MaterialTheme.colorScheme.primary
        IconButton(onClick = { open = true }, enabled = !sensitive,
            modifier = Modifier.semantics {
                contentDescription = if (sensitive) "Opaque during authentication" else "Background opacity"
            }
        ) {
            Canvas(Modifier.size(22.dp)) {
                drawCircle(tint, style = Stroke(1.6.dp.toPx()))
                drawArc(tint, 90f, 180f, true)
                for (i in -1..1) {
                    drawCircle(tint, 1.dp.toPx(), center + Offset(4.dp.toPx(), i * 4.dp.toPx()))
                }
            }
        }
        DropdownMenu(expanded = open && !sensitive, onDismissRequest = { open = false }) {
            Column(Modifier.width(280.dp).padding(horizontal = 20.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Glass appearance", style = MaterialTheme.typography.titleMedium)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text("Glass Mode", Modifier.weight(1f))
                    Switch(glass.enabled, { save(glass.copy(enabled = it)) })
                }
                Row {
                    Text("Background opacity", Modifier.weight(1f))
                    Text("${glass.opacity}%", color = tint)
                }
                Slider(value = glass.opacity.toFloat(), valueRange = 20f..100f,
                    enabled = glass.enabled,
                    onValueChange = { save(glass.copy(opacity = it.roundToInt())) },
                    modifier = Modifier.semantics { contentDescription = "Background opacity" })
                Text("20% to 100% • In-app background only", style = MaterialTheme.typography.bodySmall)
                TextButton(onClick = { save(Glass()) }) { Text("Reset to default") }
            }
        }
    }
}
