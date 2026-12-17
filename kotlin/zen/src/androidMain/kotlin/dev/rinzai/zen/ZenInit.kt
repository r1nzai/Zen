package dev.rinzai.zen

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.net.Uri

/**
 * Takes the application's context as the app starts, as libraries do with a provider in their
 * manifest: for what Zen does outside composition (the pictures' disk cache).
 */
class ZenInit : ContentProvider() {
    override fun onCreate(): Boolean {
        context?.applicationContext?.let { app = it }
        return true
    }

    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, selectionArgs: Array<out String>?, sortOrder: String?) = null
    override fun getType(uri: Uri): String? = null
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?) = 0

    internal companion object {
        private lateinit var app: Context
        val context: Context get() = app
    }
}
