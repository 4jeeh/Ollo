package dev.ollo.app.ui

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens

@Composable
fun OlloIslandOverlay(
    uiState: OlloIslandUiState,
    onToggleExpand: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val animatedWidth by animateDpAsState(
        targetValue = uiState.widthDp.dp,
        animationSpec = spring(stiffness = Spring.StiffnessMediumLow),
        label = "olloWidth",
    )
    val animatedHeight by animateDpAsState(
        targetValue = uiState.heightDp.dp,
        animationSpec = spring(stiffness = Spring.StiffnessMediumLow),
        label = "olloHeight",
    )
    val shape = RoundedCornerShape(uiState.cornerRadiusDp.dp)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .padding(top = OlloDesignTokens.Geometry.TOP_MARGIN_FLOATING_DP.dp),
        contentAlignment = Alignment.TopCenter,
    ) {
        Row(
            modifier = Modifier
                .width(animatedWidth)
                .height(animatedHeight)
                .clip(shape)
                .background(Color(OlloDesignTokens.Colors.BG_OBSIDIAN))
                .border(1.dp, Color(OlloDesignTokens.Colors.BORDER_SUBTLE), shape)
                .semantics { contentDescription = "Ollo Dynamic Island: ${uiState.summaryText}" }
                .clickable(onClick = onToggleExpand)
                .padding(horizontal = OlloDesignTokens.Spacing.MD_DP.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.Start,
        ) {
            Box(
                modifier = Modifier
                    .size(12.dp)
                    .clip(CircleShape)
                    .background(Color(OlloDesignTokens.Colors.MASCOT_AURA))
            )
            Spacer(modifier = Modifier.width(OlloDesignTokens.Spacing.SM_DP.dp))
            Text(
                text = uiState.summaryText,
                color = Color(OlloDesignTokens.Colors.TEXT_PRIMARY),
                fontSize = OlloDesignTokens.Typography.BODY_SP.sp,
                maxLines = 1,
            )
        }
    }
}
