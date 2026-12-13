package dev.ollo.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.generated.OlloDesignTokens.MascotBounds
import dev.ollo.app.generated.OlloDesignTokens.MascotGeometry as Geometry
import dev.ollo.app.generated.OlloDesignTokens.Spacing
import kotlin.math.cos
import kotlin.math.sin
import kotlin.math.sqrt
import uniffi.ollo_ffi.FfiMascotActivity
import uniffi.ollo_ffi.FfiMascotIntent
import uniffi.ollo_ffi.FfiMascotMood

internal fun mascotFaceColorArgb(mood: FfiMascotMood, monochrome: Boolean): Long {
    if (monochrome && mood != FfiMascotMood.ALERT) return Colors.TEXT_PRIMARY
    return when (mood) {
        FfiMascotMood.CALM -> Colors.MASCOT_TINT_CALM
        FfiMascotMood.CURIOUS -> Colors.MASCOT_TINT_CURIOUS
        FfiMascotMood.FOCUSED -> Colors.MASCOT_TINT_FOCUSED
        FfiMascotMood.SLEEPY -> Colors.MASCOT_TINT_SLEEPY
        FfiMascotMood.PLAYFUL -> Colors.MASCOT_TINT_PLAYFUL
        FfiMascotMood.ALERT -> Colors.MASCOT_TINT_ALERT
        FfiMascotMood.PROUD -> Colors.MASCOT_TINT_PROUD
    }
}

internal fun mascotStageHazeColorArgb(mood: FfiMascotMood): Long = when (mood) {
    FfiMascotMood.CALM -> Colors.MASCOT_AURA.withAlphaByte(18)
    FfiMascotMood.CURIOUS -> Colors.ACCENT_SKY.withAlphaByte(20)
    FfiMascotMood.FOCUSED -> Colors.ACCENT_EMERALD.withAlphaByte(13)
    FfiMascotMood.SLEEPY -> Colors.TEXT_SECONDARY.withAlphaByte(8)
    FfiMascotMood.PLAYFUL -> Colors.ACCENT_EMERALD.withAlphaByte(22)
    FfiMascotMood.ALERT -> Colors.ACCENT_AMBER.withAlphaByte(22)
    FfiMascotMood.PROUD -> Colors.ACCENT_EMERALD.withAlphaByte(20)
}

private fun Long.withAlphaByte(alpha: Long): Long = (this and 0x00FFFFFFL) or (alpha shl 24)

@Composable
internal fun OlloMascotCanvas(
    mascot: FfiMascotIntent,
    unitH: Dp,
    modifier: Modifier,
    spectrumBands: List<Float>? = null,
) {
    Canvas(modifier) {
        drawMascot(mascot, unitH, spectrumBands)
    }
}

// shortcut: Desktop expression coefficients live in mascot.rs until shared tokens expose them.
private fun DrawScope.drawMascot(mascot: FfiMascotIntent, unitH: Dp, spectrum: List<Float>?) {
    val u = unitH.coerceAtLeast(6.dp).toPx()
    val mood = mascot.mood
    val activity = mascot.activity
    val color = Color(mascotFaceColorArgb(mood, mascot.moodTintMonochrome))
    val petBoost = mascot.petBoost.coerceIn(0f, 1f)
    val pulse = if (activity == FfiMascotActivity.LISTENING_MUSIC) {
        mascot.scalePulse.coerceIn(1f, 1f + MascotBounds.MAX_SCALE_PULSE)
    } else {
        1f
    }
    val squashX = if (mood == FfiMascotMood.PLAYFUL) 1f + 0.08f * petBoost else 1f
    val squashY = if (mood == FfiMascotMood.PLAYFUL) 1f - 0.06f * petBoost else 1f
    var leftEye = Size(Geometry.RX_LEFT * u * pulse * squashX, Geometry.RY_LEFT * u * pulse * squashY)
    var rightEye = Size(Geometry.RX_RIGHT * u * pulse * squashX, Geometry.RY_RIGHT * u * pulse * squashY)
    val leftStroke = (Geometry.STROKE_LEFT * u).coerceAtLeast(1.2.dp.toPx())
    val barStroke = (Geometry.STROKE_BAR * u).coerceAtLeast(1.1.dp.toPx())
    val rightStroke = (Geometry.STROKE_RIGHT * u).coerceAtLeast(1.dp.toPx())
    var h1 = Geometry.BAR_H1 * u * squashY
    var h2 = Geometry.BAR_H2 * u * squashY
    val gapScale = if (mood == FfiMascotMood.FOCUSED || mood == FfiMascotMood.ALERT) 0.86f else 1f
    val leftGap = Geometry.GAP_LEFT * u * gapScale
    val rightGap = Geometry.GAP_RIGHT * u * gapScale
    var barGap = Geometry.BAR_GAP * u * gapScale
    val gazeLimit = MascotBounds.MAX_EYE_OFFSET_NORM
    val gazeX = mascot.gazeXNorm.coerceIn(-gazeLimit, gazeLimit)
    val gazeY = mascot.gazeYNorm.coerceIn(-gazeLimit, gazeLimit)
    var rightLift = 0f
    var barOffset = 0f
    var tilt = 0f
    when (mood) {
        FfiMascotMood.CALM -> Unit
        FfiMascotMood.CURIOUS -> {
            leftEye *= 1.07f
            rightLift = -0.09f * u
            tilt = gazeX * 8f * (Math.PI / 180).toFloat()
        }
        FfiMascotMood.FOCUSED -> {
            h1 *= gapScale
            h2 *= gapScale
        }
        FfiMascotMood.SLEEPY -> {
            h1 *= 0.46f
            h2 *= 0.46f
            barOffset = 0.16f * u
        }
        FfiMascotMood.PLAYFUL -> {
            val alternate = 0.14f * (0.5f + 0.5f * petBoost)
            h1 *= 1f + alternate
            h2 *= 1f - alternate * 0.7f
        }
        FfiMascotMood.ALERT -> {
            leftEye *= 1.05f
            rightEye *= 1.05f
            h1 *= 1.02f
            h2 *= 1.02f
        }
        FfiMascotMood.PROUD -> {
            h1 *= 1.08f
            h2 *= 1.08f
            barOffset = -0.06f * u
        }
    }

    var leftWave = 0f
    var bar1Wave = 0f
    var bar2Wave = 0f
    var rightWave = 0f
    when (activity) {
        FfiMascotActivity.IDLE, FfiMascotActivity.WORKING_FOCUS -> Unit
        FfiMascotActivity.LISTENING_MUSIC -> {
            val band1 = spectrum?.getOrNull(1) ?: 0.55f
            val band2 = spectrum?.getOrNull(4) ?: 0.35f
            h1 *= 0.55f + 0.60f * band1.coerceIn(0f, 1f)
            h2 *= 0.55f + 0.60f * band2.coerceIn(0f, 1f)
        }
        FfiMascotActivity.GREETING -> {
            leftWave = -0.07f * u
            bar1Wave = -0.10f * u
            bar2Wave = -0.05f * u
            rightWave = -0.08f * u
        }
        FfiMascotActivity.HOLDING_FILE -> {
            barGap *= 3.15f
            leftWave = 0.04f * u
            rightWave = leftWave
        }
        FfiMascotActivity.THINKING -> {
            leftWave = -0.03f * u
            bar1Wave = -0.09f * u
            bar2Wave = 0.07f * u
            rightWave = -0.04f * u
        }
    }

    val leftWidth = leftEye.width * 2f + leftStroke
    val rightWidth = rightEye.width * 2f + rightStroke
    val totalWidth = leftWidth + leftGap + barStroke * 2f + barGap + rightGap + rightWidth
    val showDetails = unitH >= 24.dp
    val startX = center.x - totalWidth / 2f + if (showDetails) gazeX * u * 0.08f else 0f
    val y = center.y + if (showDetails) gazeY * u * 0.06f else 0f
    val left = Offset(startX + leftWidth / 2f, y + leftWave)
    val bar1 = Offset(startX + leftWidth + leftGap + barStroke / 2f, y + Geometry.BAR_Y_ALIGN * u + barOffset + bar1Wave)
    val bar2 = Offset(bar1.x + barStroke + barGap, y + Geometry.BAR_Y_ALIGN * u + barOffset + (h1 - h2) / 2f + bar2Wave)
    val right = Offset(bar2.x + barStroke / 2f + rightGap + rightWidth / 2f, y + Geometry.SMALL_Y_ALIGN * u + rightLift + rightWave)
    val blink = mascot.blinkProgress.coerceIn(0f, 1f)

    // Leave room for gaze shifts, the alert ring and the proud sparkle on narrow stages.
    val fit = (size.width / (totalWidth + Spacing.LG_DP.dp.toPx())).coerceAtMost(1f)
    if (fit <= 0f) return
    scale(fit) {
        drawEye(left, leftEye, leftStroke, mood, blink, color)
        if (mood == FfiMascotMood.ALERT) {
            drawCircle(
                color.copy(alpha = 115 / 255f),
                radius = leftEye.width + leftStroke * 0.72f + 0.06f * u,
                center = left,
                style = roundStroke((0.055f * u).coerceAtLeast(0.8.dp.toPx())),
            )
        }
        drawBar(bar1, h1, barStroke, tilt, color)
        drawBar(bar2, h2, barStroke, tilt, color)
        if (activity == FfiMascotActivity.HOLDING_FILE) {
            drawHeldFile(Offset((bar1.x + bar2.x) / 2f, bar2.y), barGap, h2, u, unitH, color)
        }
        drawEye(right, rightEye, rightStroke, mood, blink, color)
        if (mood == FfiMascotMood.PROUD && showDetails) {
            drawSparkle(right + Offset(rightEye.width * 1.15f, -rightEye.height * 1.35f), 0.16f * u, color)
        }
    }
}

private fun roundStroke(width: Float) = Stroke(width = width, cap = StrokeCap.Round, join = StrokeJoin.Round)

private fun DrawScope.drawEye(
    eye: Offset,
    radii: Size,
    width: Float,
    mood: FfiMascotMood,
    blink: Float,
    color: Color,
) {
    val (x, y) = eye
    val (rx, ry) = radii
    val stroke = roundStroke(width)
    when (mood) {
        FfiMascotMood.CALM, FfiMascotMood.CURIOUS, FfiMascotMood.ALERT -> {
            if (blink >= 0.85f) {
                drawLine(color, Offset(x - rx, y), Offset(x + rx, y), width, StrokeCap.Round)
            } else {
                val compressed = (ry * (1f - blink * 0.85f)).coerceAtLeast(width * 0.2f)
                drawOval(color, Offset(x - rx, y - compressed), Size(rx * 2f, compressed * 2f), style = stroke)
            }
        }
        FfiMascotMood.FOCUSED -> {
            val flatTop = 0.56f
            val top = y - ry * flatTop
            val chord = rx * sqrt(1f - flatTop * flatTop)
            val kx = rx * 0.55228f
            val ky = ry * 0.55228f
            val approachTop = top + (y - top) * 0.45f
            val approachSide = y - ky * 0.35f
            val path = Path().apply {
                moveTo(x - chord, top)
                lineTo(x + chord, top)
                cubicTo(x + rx, approachTop, x + rx, approachSide, x + rx, y)
                cubicTo(x + rx, y + ky, x + kx, y + ry, x, y + ry)
                cubicTo(x - kx, y + ry, x - rx, y + ky, x - rx, y)
                cubicTo(x - rx, approachSide, x - rx, approachTop, x - chord, top)
                close()
            }
            drawPath(path, color, style = stroke)
        }
        FfiMascotMood.SLEEPY -> drawEyeArc(eye, radii, -0.10f, 0.82f, color, stroke)
        FfiMascotMood.PLAYFUL -> drawEyeArc(eye, radii, 0.26f, -0.94f, color, stroke)
        FfiMascotMood.PROUD -> drawEyeArc(eye, radii, 0.34f, -1.12f, color, stroke)
    }
}

private fun DrawScope.drawEyeArc(eye: Offset, radii: Size, edge: Float, apex: Float, color: Color, stroke: Stroke) {
    val edgeY = eye.y + radii.height * edge
    val path = Path().apply {
        moveTo(eye.x - radii.width, edgeY)
        quadraticTo(eye.x, eye.y + radii.height * apex, eye.x + radii.width, edgeY)
    }
    drawPath(path, color, style = stroke)
}

private fun DrawScope.drawBar(at: Offset, height: Float, width: Float, tilt: Float, color: Color) {
    val half = (height / 2f).coerceAtLeast(1.dp.toPx())
    val delta = Offset(sin(tilt) * half, -cos(tilt) * half)
    drawLine(color, at + delta, at - delta, width, StrokeCap.Round)
}

private fun DrawScope.drawHeldFile(
    at: Offset,
    gap: Float,
    barHeight: Float,
    u: Float,
    unitH: Dp,
    color: Color,
) {
    if (unitH < 20.dp) {
        drawCircle(color, (0.095f * u).coerceAtLeast(1.4.dp.toPx()), at)
        return
    }
    val width = (gap * 0.52f).coerceAtLeast(6.dp.toPx())
    val height = (barHeight * 0.72f).coerceAtLeast(8.dp.toPx())
    val topLeft = at - Offset(width / 2f, height / 2f)
    val size = Size(width, height)
    val corner = CornerRadius((0.07f * u).coerceAtLeast(1.5.dp.toPx()))
    drawRoundRect(color.copy(alpha = 34 / 255f), topLeft, size, corner)
    drawRoundRect(
        color.copy(alpha = 215 / 255f), topLeft, size, corner,
        style = roundStroke((0.06f * u).coerceAtLeast(1.dp.toPx())),
    )
    val lineWidth = (0.045f * u).coerceAtLeast(0.8.dp.toPx())
    val lineColor = color.copy(alpha = 200 / 255f)
    val lineStart = topLeft.x + width * 0.24f
    val lineY = height * 0.14f
    drawLine(lineColor, Offset(lineStart, at.y - lineY), Offset(at.x + width * 0.26f, at.y - lineY), lineWidth, StrokeCap.Round)
    drawLine(lineColor, Offset(lineStart, at.y + lineY), Offset(at.x + width * 0.22f, at.y + lineY), lineWidth, StrokeCap.Round)
}

private fun DrawScope.drawSparkle(at: Offset, radius: Float, color: Color) {
    val (x, y) = at
    val inner = radius * 0.28f * 0.4f
    val path = Path().apply {
        moveTo(x, y - radius)
        quadraticTo(x + inner, y - inner, x + radius, y)
        quadraticTo(x + inner, y + inner, x, y + radius)
        quadraticTo(x - inner, y + inner, x - radius, y)
        quadraticTo(x - inner, y - inner, x, y - radius)
        close()
    }
    drawPath(path, color)
}
