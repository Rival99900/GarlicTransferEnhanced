package com.garlictransfer.android.ui.components

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.PriorityHigh
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.garlictransfer.android.R

enum class StripState { Active, Attention, Done, Error }

/** The part of the work that is done, or null when nobody can tell yet. */
fun stripShare(done: Long, total: Long): Float? = if (total > 0) (done.toDouble() / total).coerceIn(0.0, 1.0).toFloat() else null

/**
 * GarlicTransfer Enhanced 0.7.0: where a transfer is, as at the top of the
 * window on a computer: a ring, the road of its steps and a bar.
 */
@Composable
fun TransferStrip(
    title: String,
    icon: ImageVector,
    steps: List<String>,
    at: Int,
    state: StripState,
    detail: String,
    modifier: Modifier = Modifier,
    done: Long = 0,
    total: Long = 0,
) {
    val scheme = MaterialTheme.colorScheme
    val color = when (state) {
        StripState.Active -> scheme.tertiary
        StripState.Attention -> scheme.primary
        StripState.Done -> scheme.tertiary
        StripState.Error -> scheme.error
    }
    val share = if (state == StripState.Done) 1f else stripShare(done, total)
    Surface(modifier = modifier.fillMaxWidth(), color = scheme.surfaceVariant) {
        Column(modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                StripRing(share, color, state == StripState.Active, when (state) {
                    StripState.Done -> Icons.Outlined.Check
                    StripState.Error -> Icons.Outlined.PriorityHigh
                    else -> icon
                })
                Column(modifier = Modifier.weight(1f)) {
                    Text(title, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
                    if (detail.isNotEmpty()) {
                        Text(
                            detail,
                            style = MaterialTheme.typography.bodySmall,
                            color = if (state == StripState.Error) scheme.error else scheme.onSurfaceVariant,
                            // What to do on the PS5 is never cut.
                            maxLines = if (state == StripState.Attention) Int.MAX_VALUE else 3,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                        )
                    }
                    if (total > 0 && state == StripState.Active) {
                        Text(
                            stringResource(R.string.strip_amount, formatBytes(done.coerceAtMost(total)), formatBytes(total)),
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant,
                        )
                    }
                }
                if (share != null && state == StripState.Active) {
                    Text("${(share * 100).toInt()} %", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold, color = color)
                }
            }
            StripBar(share, color, state == StripState.Active)
            // Four words side by side: past this size they would be cut in two.
            val density = LocalDensity.current
            val label = MaterialTheme.typography.labelSmall.let { it.copy(fontSize = it.fontSize * (density.fontScale.coerceAtMost(1.1f) / density.fontScale), lineHeight = TextUnit.Unspecified, letterSpacing = 0.sp) }
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                steps.forEachIndexed { index, step ->
                    val passed = index < at || state == StripState.Done
                    val here = index == at && !passed
                    Column(modifier = Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Box(
                            modifier = Modifier.size(20.dp).clip(CircleShape).background(if (passed || here) color else scheme.outlineVariant),
                            contentAlignment = Alignment.Center,
                        ) {
                            if (passed) {
                                Icon(Icons.Outlined.Check, contentDescription = null, tint = scheme.onTertiary, modifier = Modifier.size(14.dp))
                            } else {
                                Text("${index + 1}", style = MaterialTheme.typography.labelSmall, color = if (here) scheme.onTertiary else scheme.onSurfaceVariant)
                            }
                        }
                        Text(
                            step,
                            style = label,
                            fontWeight = if (here) FontWeight.Bold else FontWeight.Normal,
                            color = if (here) scheme.onSurface else scheme.onSurfaceVariant,
                            textAlign = TextAlign.Center,
                        )
                    }
                }
            }
        }
    }
}

/** The icon in a ring: the ring fills up, or turns while nobody knows how long it takes. */
@Composable
private fun StripRing(share: Float?, color: Color, moving: Boolean, icon: ImageVector) {
    val turn by rememberInfiniteTransition(label = "ring").animateFloat(0f, 360f, infiniteRepeatable(tween(1400, easing = LinearEasing)), label = "turn")
    val filled by animateFloatAsState(share ?: 0f, tween(300), label = "share")
    val road = MaterialTheme.colorScheme.outlineVariant
    Box(modifier = Modifier.size(44.dp), contentAlignment = Alignment.Center) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val wide = 4.dp.toPx()
            val corner = Offset(wide / 2, wide / 2)
            val size = Size(size.width - wide, size.height - wide)
            drawArc(road, 0f, 360f, false, corner, size, style = Stroke(wide))
            if (share != null) {
                drawArc(color, -90f, 360f * filled, false, corner, size, style = Stroke(wide, cap = StrokeCap.Round))
            } else if (moving) {
                drawArc(color, turn, 90f, false, corner, size, style = Stroke(wide, cap = StrokeCap.Round))
            }
        }
        Icon(icon, contentDescription = null, tint = color, modifier = Modifier.size(20.dp))
    }
}

/** A light runs along the bar while the work goes on. */
@Composable
private fun StripBar(share: Float?, color: Color, moving: Boolean) {
    val light by rememberInfiniteTransition(label = "bar").animateFloat(-0.4f, 1.2f, infiniteRepeatable(tween(1600, easing = LinearEasing)), label = "light")
    val filled by animateFloatAsState(share ?: 0f, tween(300), label = "share")
    val road = MaterialTheme.colorScheme.outlineVariant
    Canvas(
        modifier = Modifier.fillMaxWidth().height(8.dp).clip(RoundedCornerShape(4.dp)).semantics {
            progressBarRangeInfo = if (share != null) ProgressBarRangeInfo(share, 0f..1f) else ProgressBarRangeInfo.Indeterminate
        },
    ) {
        drawRect(road)
        val wide = if (share != null) size.width * filled else if (moving) size.width else 0f
        if (share != null) drawRect(Brush.horizontalGradient(listOf(color.copy(alpha = 0.65f), color)), size = Size(wide, size.height))
        if (moving && wide > 0f) {
            val start = light * wide
            val bright = if (share != null) Color.White.copy(alpha = 0.45f) else color
            drawRect(
                Brush.horizontalGradient(listOf(Color.Transparent, bright, Color.Transparent), startX = start, endX = start + wide * 0.4f),
                topLeft = Offset(start.coerceAtLeast(0f), 0f),
                size = Size((wide * 0.4f).coerceAtMost((wide - start).coerceAtLeast(0f)), size.height),
            )
        }
    }
}
