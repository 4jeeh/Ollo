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
import dev.ollo.app.generated.OlloDesignTokens.MascotExpression as Expr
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
    val squashX = if (mood == FfiMascotMood.PLAYFUL) 1f + Expr.SQUASH_X_BOOST * petBoost else 1f
    val squashY = if (mood == FfiMascotMood.PLAYFUL) 1f - Expr.SQUASH_Y_BOOST * petBoost else 1f
    var leftEye = Size(Geometry.RX_LEFT * u * pulse * squashX, Geometry.RY_LEFT * u * pulse * squashY)
    var rightEye = Size(Geometry.RX_RIGHT * u * pulse * squashX, Geometry.RY_RIGHT * u * pulse * squashY)
    val leftStroke = (Geometry.STROKE_LEFT * u).coerceAtLeast(1.2.dp.toPx())
    val barStroke = (Geometry.STROKE_BAR * u).coerceAtLeast(1.1.dp.toPx())
    val rightStroke = (Geometry.STROKE_RIGHT * u).coerceAtLeast(1.dp.toPx())
    var h1 = Geometry.BAR_H1 * u * squashY
    var h2 = Geometry.BAR_H2 * u * squashY
    val gapScale = if (mood == FfiMascotMood.FOCUSED || mood == FfiMascotMood.ALERT) {
        Expr.FOCUSED_OR_ALERT_GAP_SCALE
    } else 1f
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
            leftEye *= Expr.CURIOUS_EYE_SCALE
            rightLift = Expr.CURIOUS_RIGHT_LIFT * u
            tilt = gazeX * Expr.CURIOUS_MAX_TILT_DEG * (Math.PI / 180).toFloat()
        }
        FfiMascotMood.FOCUSED -> {
            h1 *= Expr.FOCUSED_BAR_SCALE
            h2 *= Expr.FOCUSED_BAR_SCALE
        }
        FfiMascotMood.SLEEPY -> {
            h1 *= Expr.SLEEPY_BAR_SCALE
            h2 *= Expr.SLEEPY_BAR_SCALE
            barOffset = Expr.SLEEPY_BAR_Y_OFFSET * u
        }
        FfiMascotMood.PLAYFUL -> {
            val alternate = Expr.PLAYFUL_ALT_AMP * (Expr.PLAYFUL_ALT_BASE + Expr.PLAYFUL_ALT_SCALE * petBoost)
            h1 *= 1f + alternate
            h2 *= 1f - alternate * Expr.PLAYFUL_H2_DAMPING
        }
        FfiMascotMood.ALERT -> {
            leftEye *= Expr.ALERT_EYE_SCALE
            rightEye *= Expr.ALERT_EYE_SCALE
            h1 *= Expr.ALERT_BAR_SCALE
            h2 *= Expr.ALERT_BAR_SCALE
        }
        FfiMascotMood.PROUD -> {
            h1 *= Expr.PROUD_BAR_SCALE
            h2 *= Expr.PROUD_BAR_SCALE
            barOffset = Expr.PROUD_BAR_Y_OFFSET * u
        }
    }

    var leftWave = 0f
    var bar1Wave = 0f
    var bar2Wave = 0f
    var rightWave = 0f
    when (activity) {
        FfiMascotActivity.IDLE, FfiMascotActivity.WORKING_FOCUS -> Unit
        FfiMascotActivity.LISTENING_MUSIC -> {
            val band1 = spectrum?.getOrNull(1) ?: Expr.MUSIC_FALLBACK_B1
            val band2 = spectrum?.getOrNull(4) ?: Expr.MUSIC_FALLBACK_B2
            h1 *= Expr.MUSIC_BAR_BASE + Expr.MUSIC_BAR_GAIN * band1.coerceIn(0f, 1f)
            h2 *= Expr.MUSIC_BAR_BASE + Expr.MUSIC_BAR_GAIN * band2.coerceIn(0f, 1f)
        }
        FfiMascotActivity.GREETING -> {
            leftWave = Expr.WAVE_GREET_LEFT * u
            bar1Wave = Expr.WAVE_GREET_BAR1 * u
            bar2Wave = Expr.WAVE_GREET_BAR2 * u
            rightWave = Expr.WAVE_GREET_RIGHT * u
        }
        FfiMascotActivity.HOLDING_FILE -> {
            barGap *= Expr.HOLDING_FILE_GAP_SCALE
            leftWave = Expr.WAVE_HOLD_EYE * u
            rightWave = leftWave
        }
        FfiMascotActivity.THINKING -> {
            leftWave = Expr.WAVE_THINK_LEFT * u
            bar1Wave = Expr.WAVE_THINK_BAR1 * u
            bar2Wave = Expr.WAVE_THINK_BAR2 * u
            rightWave = Expr.WAVE_THINK_RIGHT * u
        }
    }

    val leftWidth = leftEye.width * 2f + leftStroke
    val rightWidth = rightEye.width * 2f + rightStroke
    val totalWidth = leftWidth + leftGap + barStroke * 2f + barGap + rightGap + rightWidth
    val showDetails = unitH >= Expr.DETAIL_MIN_UNIT_H.dp
    val startX = center.x - totalWidth / 2f + if (showDetails) gazeX * u * Expr.GAZE_SHIFT_X else 0f
    val y = center.y + if (showDetails) gazeY * u * Expr.GAZE_SHIFT_Y else 0f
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
                color.copy(alpha = Expr.ALERT_RING_ALPHA),
                radius = leftEye.width + leftStroke * 0.72f + Expr.ALERT_RING_OFFSET * u,
                center = left,
                style = roundStroke((Expr.ALERT_RING_STROKE_RATIO * u).coerceAtLeast(0.8.dp.toPx())),
            )
        }
        drawBar(bar1, h1, barStroke, tilt, color)
        drawBar(bar2, h2, barStroke, tilt, color)
        if (activity == FfiMascotActivity.HOLDING_FILE) {
            drawHeldFile(Offset((bar1.x + bar2.x) / 2f, bar2.y), barGap, h2, u, unitH, color)
        }
        drawEye(right, rightEye, rightStroke, mood, blink, color)
        if (mood == FfiMascotMood.PROUD && showDetails) {
            val offset = Offset(rightEye.width * Expr.PROUD_SPARKLE_OFFSET_X, rightEye.height * Expr.PROUD_SPARKLE_OFFSET_Y)
            drawSparkle(right + offset, Expr.PROUD_SPARKLE_SIZE * u, color)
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
            if (blink >= Expr.BLINK_THRESHOLD) {
                drawLine(color, Offset(x - rx, y), Offset(x + rx, y), width, StrokeCap.Round)
            } else {
                val compressed = (ry * (1f - blink * Expr.BLINK_COMPRESS))
                    .coerceAtLeast(width * Expr.BLINK_MIN_STROKE_SCALE)
                drawOval(color, Offset(x - rx, y - compressed), Size(rx * 2f, compressed * 2f), style = stroke)
            }
        }
        FfiMascotMood.FOCUSED -> {
            val flatTop = Expr.FOCUSED_FLAT_TOP
            val top = y - ry * flatTop
            val chord = rx * sqrt(1f - flatTop * flatTop)
            val kx = rx * Expr.FOCUSED_KAPPA
            val ky = ry * Expr.FOCUSED_KAPPA
            val approachTop = top + (y - top) * Expr.FOCUSED_APPROACH_TOP
            val approachSide = y - ky * Expr.FOCUSED_APPROACH_SIDE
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
        FfiMascotMood.SLEEPY -> drawEyeArc(eye, radii, Expr.SLEEPY_ARC_EDGE, Expr.SLEEPY_ARC_APEX, color, stroke)
        FfiMascotMood.PLAYFUL -> drawEyeArc(eye, radii, Expr.PLAYFUL_ARC_EDGE, Expr.PLAYFUL_ARC_APEX, color, stroke)
        FfiMascotMood.PROUD -> drawEyeArc(eye, radii, Expr.PROUD_ARC_EDGE, Expr.PROUD_ARC_APEX, color, stroke)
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
    if (unitH < Expr.HELD_FILE_MIN_UNIT_H.dp) {
        drawCircle(color, (Expr.HELD_FILE_DOT_RADIUS * u).coerceAtLeast(1.4.dp.toPx()), at)
        return
    }
    val width = (gap * Expr.HELD_FILE_WIDTH_RATIO).coerceAtLeast(6.dp.toPx())
    val height = (barHeight * Expr.HELD_FILE_HEIGHT_RATIO).coerceAtLeast(8.dp.toPx())
    val topLeft = at - Offset(width / 2f, height / 2f)
    val size = Size(width, height)
    val corner = CornerRadius((Expr.HELD_FILE_CORNER_RATIO * u).coerceAtLeast(1.5.dp.toPx()))
    drawRoundRect(color.copy(alpha = 34 / 255f), topLeft, size, corner)
    drawRoundRect(
        color.copy(alpha = 215 / 255f), topLeft, size, corner,
        style = roundStroke((Expr.HELD_FILE_STROKE_RATIO * u).coerceAtLeast(1.dp.toPx())),
    )
    val lineWidth = (Expr.HELD_FILE_LINE_STROKE_RATIO * u).coerceAtLeast(0.8.dp.toPx())
    val lineColor = color.copy(alpha = 200 / 255f)
    val lineStart = topLeft.x + width * 0.24f
    val lineY = height * 0.14f
    drawLine(lineColor, Offset(lineStart, at.y - lineY), Offset(at.x + width * 0.26f, at.y - lineY), lineWidth, StrokeCap.Round)
    drawLine(lineColor, Offset(lineStart, at.y + lineY), Offset(at.x + width * 0.22f, at.y + lineY), lineWidth, StrokeCap.Round)
}

private fun DrawScope.drawSparkle(at: Offset, radius: Float, color: Color) {
    val (x, y) = at
    val inner = radius * Expr.SPARKLE_INNER_RATIO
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
