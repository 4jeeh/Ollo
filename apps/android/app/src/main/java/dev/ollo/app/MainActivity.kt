package dev.ollo.app

import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ollo.app.bridge.FallbackOlloCoreBridge
import dev.ollo.app.generated.OlloDesignTokens
import dev.ollo.app.ui.OlloIslandOverlay

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val bridge = FallbackOlloCoreBridge()

        setContent {
            var uiState by remember { mutableStateOf(bridge.currentState()) }

            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color(OlloDesignTokens.Colors.BG_OBSIDIAN))
                    .padding(OlloDesignTokens.Spacing.LG_DP.dp),
                verticalArrangement = Arrangement.Top,
            ) {
                OlloIslandOverlay(
                    uiState = uiState,
                    onToggleExpand = { uiState = bridge.toggleExpanded() },
                )
                Spacer(modifier = Modifier.height(24.dp))
                Text(
                    text = "Ollo Android Host (API 31+)",
                    color = Color(OlloDesignTokens.Colors.TEXT_PRIMARY),
                    fontSize = OlloDesignTokens.Typography.HEADLINE_SP.sp,
                )
                Spacer(modifier = Modifier.height(12.dp))
                Button(onClick = {
                    startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
                }) {
                    Text("Enable Ollo Accessibility Overlay")
                }
                Spacer(modifier = Modifier.height(8.dp))
                Button(onClick = {
                    startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
                }) {
                    Text("Enable Media & Notification Listener")
                }
                Spacer(modifier = Modifier.height(8.dp))
                Button(onClick = {
                    uiState = bridge.triggerVolumeHud(74)
                }) {
                    Text("Preview Volume Peek")
                }
            }
        }
    }
}
