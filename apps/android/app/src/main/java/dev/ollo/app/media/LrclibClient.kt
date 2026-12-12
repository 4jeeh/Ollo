package dev.ollo.app.media

import androidx.annotation.WorkerThread
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import uniffi.ollo_ffi.FfiLyricsDocument
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.buildLrclibUrl
import uniffi.ollo_ffi.parseLrclibResponse
import uniffi.ollo_ffi.resolveLyricLine

private const val MAX_BODY = 256 * 1024

internal fun InputStream.readLyricsBody(): ByteArray? {
    val output = ByteArrayOutputStream()
    val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
    while (!Thread.currentThread().isInterrupted) {
        val count = read(buffer, 0, minOf(buffer.size, MAX_BODY - output.size() + 1))
        if (count < 0) return output.toByteArray()
        if (count == 0 || count + output.size() > MAX_BODY) return null
        output.write(buffer, 0, count)
    }
    return null
}

private fun download(url: String): ByteArray? {
    val connection = URL(url).openConnection() as HttpURLConnection
    try {
        connection.instanceFollowRedirects = false
        connection.connectTimeout = 5000
        connection.readTimeout = 5000
        connection.setRequestProperty("User-Agent", "Ollo Android")
        if (connection.responseCode != HttpURLConnection.HTTP_OK || connection.contentLengthLong > MAX_BODY) return null
        return connection.inputStream.use { it.readLyricsBody() }
    } finally {
        connection.disconnect()
    }
}

internal data class Track(val title: String, val artist: String, val album: String, val durationMs: ULong) {
    constructor(media: FfiMediaInput) : this(media.title, media.artist, media.album, media.durationMs)
}

// Confined to the coordinator's single conflated lyrics consumer, including all UniFFI calls.
internal class LrclibClient(
    private val url: (String, String, String?, UInt?) -> String? = ::buildLrclibUrl,
    private val fetch: (String) -> ByteArray? = ::download,
    private val parse: (ByteArray) -> FfiLyricsDocument? = ::parseLrclibResponse,
    private val resolve: (FfiLyricsDocument, ULong, Int) -> String? = ::resolveLyricLine,
) {
    private val cache = LinkedHashMap<Track, FfiLyricsDocument?>(16, .75f, true)

    @WorkerThread
    fun line(media: FfiMediaInput): String? {
        val key = Track(media)
        if (!cache.containsKey(key)) {
            val seconds = (key.durationMs / 1000u).coerceAtMost(UInt.MAX_VALUE.toULong()).toUInt()
            cache[key] = safely {
                url(key.title, key.artist, key.album.ifBlank { null }, seconds.takeIf { it > 0u })
                    ?.let(fetch)?.let(parse)
            }
            if (cache.size > 16) cache.remove(cache.keys.first())
        }
        val document = cache[key] ?: return null
        return safely { resolve(document, media.positionMs, 0) }
    }

    private inline fun <T> safely(block: () -> T?): T? = runCatching(block).getOrElse {
        if (it !is Exception && it !is LinkageError) throw it
        null
    }
}
