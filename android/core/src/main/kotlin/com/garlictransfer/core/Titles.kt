package com.garlictransfer.core

import java.util.zip.GZIPInputStream

/** Game names by title ID: the list of the desktop app (data/titles.tsv.gz). */
object Titles {
    private val names: Map<String, String> by lazy {
        val packed = Titles::class.java.getResourceAsStream("/titles.tsv.gz") ?: return@lazy emptyMap()
        GZIPInputStream(packed).bufferedReader(Charsets.UTF_8).useLines { lines ->
            lines.mapNotNull { line -> line.split('\t', limit = 2).takeIf { it.size == 2 }?.let { it[0] to it[1] } }.toMap()
        }
    }

    fun name(id: String): String? = names[id.uppercase()]

    /** "Astro Bot - PPSA21567", or the title ID alone when the game is not known. */
    fun label(id: String): String = name(id)?.let { "$it - $id" } ?: id
}
