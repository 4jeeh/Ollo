package dev.ollo.app

import android.content.Intent
import android.os.Bundle
import android.os.SystemClock
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.createOlloCoreBridge
import dev.ollo.app.generated.OlloDesignTokens
import dev.ollo.app.overlay.OlloAccessibilityService
import dev.ollo.app.ui.OlloIslandHost
import dev.ollo.app.ui.rememberOlloIslandState

class MainActivity : ComponentActivity() {
    private lateinit var bridge: OlloCoreBridge

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        bridge = createOlloCoreBridge(resources.configuration.locales[0].toLanguageTag())

        setContent {
            val uiState = if (OlloAccessibilityService.overlayVisible) null else rememberOlloIslandState(bridge)

            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color(OlloDesignTokens.Colors.BG_OBSIDIAN))
                    .verticalScroll(rememberScrollState())
                    .padding(OlloDesignTokens.Spacing.LG_DP.dp),
                verticalArrangement = Arrangement.spacedBy(OlloDesignTokens.Spacing.SM_DP.dp),
            ) {
                if (uiState != null) OlloIslandHost(
                    bridge = bridge,
                    state = uiState,
                    modifier = Modifier.padding(top = OlloDesignTokens.Geometry.TOP_MARGIN_FLOATING_DP.dp),
                ) else Spacer(Modifier.height(OlloDesignTokens.Geometry.MIN_TOUCH_TARGET_DP.dp))
                Text(
                    text = "Ollo Android Host (API 31+)",
                    color = Color(OlloDesignTokens.Colors.TEXT_PRIMARY),
                    fontSize = OlloDesignTokens.Typography.HEADLINE_SP.sp,
                )
                Button(onClick = {
                    startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
                }) {
                    Text("Enable Ollo Accessibility Overlay")
                }
                Button(onClick = {
                    startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
                }) {
                    Text("Enable Media & Notification Listener")
                }
                if (uiState != null) Button(onClick = {
                    uiState.value = bridge.triggerVolumeHud(74, SystemClock.uptimeMillis())
                }) {
                    Text("Preview Volume Peek")
                }
            }
        }
    }

    override fun onDestroy() {
        try {
            bridge.close()
        } finally {
            super.onDestroy()
        }
    }
}
