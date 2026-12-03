package dev.ollo.app

import dev.ollo.app.generated.OlloDesignTokens
import org.junit.Assert.assertTrue
import org.junit.Test

class DesignTokensTest {
    @Test
    fun geometryTokensMaintainStrictOrdering() {
        assertTrue(
            OlloDesignTokens.Geometry.COLLAPSED_WIDTH_DP < OlloDesignTokens.Geometry.COMPACT_WIDTH_DP
        )
        assertTrue(
            OlloDesignTokens.Geometry.COMPACT_WIDTH_DP < OlloDesignTokens.Geometry.EXPANDED_WIDTH_DP
        )
        assertTrue(OlloDesignTokens.Geometry.MIN_TOUCH_TARGET_DP >= 44.0f)
    }
}
