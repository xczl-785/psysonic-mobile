// Android native local source: SAF tree permission, no media copies and no broad storage access.
package dev.psysonic.player

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.system.Os
import android.system.OsConstants
import android.util.Log
import androidx.annotation.Keep
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

// Rust resolves this class and static methods by their exact JVM names, including release R8 builds.
@Keep
object PsysonicLocalLibrary {
    private const val TAG = "PsysonicLocalLibrary"
    private fun prefs(context: Context) = context.getSharedPreferences("psysonic-local-roots", Context.MODE_PRIVATE)

    fun pick(activity: Activity, requestCode: Int) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(
            Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION
        )
        activity.startActivityForResult(intent, requestCode)
    }

    fun accept(context: Context, data: Intent): String {
        val tree = data.data ?: error("No directory selected")
        require(data.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION != 0)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val prefs = prefs(context)
        prefs.all.entries.firstOrNull { it.value == tree.toString() }?.let { return it.key }
        val id = UUID.randomUUID().toString()
        check(prefs.edit().putString(id, tree.toString()).commit())
        return id
    }

    private fun tree(context: Context, root: String): Uri {
        val value = prefs(context).getString(root, null) ?: error("Directory permission is missing")
        val uri = Uri.parse(value)
        check(context.contentResolver.persistedUriPermissions.any { it.uri == uri && it.isReadPermission }) {
            "Directory permission is missing"
        }
        return uri
    }

    private val columns = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME,
        Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED, Document.COLUMN_FLAGS)

    /** One cursor per folder; no DocumentFile per-entry IPC. Locator is document ID, not a path. */
    @JvmStatic fun list(context: Context, root: String): String = runCatching {
        val tree = tree(context, root)
        val resolver = context.contentResolver
        val rootDoc = DocumentsContract.getTreeDocumentId(tree)
        val name = resolver.query(DocumentsContract.buildDocumentUriUsingTree(tree, rootDoc),
            arrayOf(Document.COLUMN_DISPLAY_NAME), null, null, null)?.use { c ->
                check(c.moveToFirst()); c.getString(0)
        } ?: error("Directory is unavailable")
        val result = JSONArray()
        val stack = ArrayDeque<Pair<String, String>>()
        val visited = HashSet<String>()
        stack.add(rootDoc to "")
        while (stack.isNotEmpty()) {
            val (parent, relative) = stack.removeLast()
            if (!visited.add(parent)) continue
            val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, parent)
            val cursor = resolver.query(children, columns, null, null, null) ?: error("Directory is unavailable")
            cursor.use { c ->
                // A loading provider does not represent an authoritative complete snapshot.
                check(!c.extras.getBoolean(DocumentsContract.EXTRA_LOADING, false)) { "Directory is still loading" }
                while (c.moveToNext()) {
                    val id = c.getString(0) ?: error("Missing document identifier")
                    val display = c.getString(1) ?: error("Missing display name")
                    val mime = c.getString(2)
                    if (display.isEmpty() || display == "." || display == ".." || '/' in display || '\\' in display) continue
                    val path = if (relative.isEmpty()) display else "$relative/$display"
                    val dir = mime == Document.MIME_TYPE_DIR
                    result.put(JSONObject().put("locator", id).put("relativePath", path).put("directory", dir)
                        .put("size", if (c.isNull(3)) 0 else c.getLong(3).coerceAtLeast(0))
                        .put("modifiedMs", if (c.isNull(4)) 0 else c.getLong(4))
                        .put("unavailable", !c.isNull(5) && c.getInt(5) and Document.FLAG_PARTIAL != 0))
                    if (dir) stack.add(id to path)
                }
            }
        }
        JSONObject().put("name", name).put("entries", result).toString()
    }.getOrElse { e ->
        Log.e(TAG, "SAF list failed", e)
        throw e
    }

    /** Ownership moves to Rust only after seeking succeeds. No /proc/self/fd path. */
    @JvmStatic fun open(context: Context, root: String, locator: String): Int = runCatching {
        val tree = tree(context, root)
        val document = DocumentsContract.buildDocumentUriUsingTree(tree, locator)
        val available = context.contentResolver.query(document, arrayOf(Document.COLUMN_FLAGS), null, null, null)?.use { c ->
            c.moveToFirst() && (c.isNull(0) || c.getInt(0) and Document.FLAG_PARTIAL == 0)
        } ?: false
        check(available) { "Original is unavailable" }
        val descriptor = context.contentResolver.openFileDescriptor(document, "r") ?: error("Original is unavailable")
        descriptor.use { fd ->
            Os.lseek(fd.fileDescriptor, 0, OsConstants.SEEK_END)
            Os.lseek(fd.fileDescriptor, 0, OsConstants.SEEK_SET)
            fd.detachFd()
        }
    }.getOrElse { e ->
        Log.e(TAG, "SAF open failed", e)
        throw e
    }
}
