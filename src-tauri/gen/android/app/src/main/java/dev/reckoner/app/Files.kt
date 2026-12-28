package dev.reckoner.app

import android.Manifest
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.Settings
import android.webkit.JavascriptInterface
import android.webkit.MimeTypeMap
import androidx.core.content.FileProvider
import java.io.File

/** What the page asks of Android about files (src/lib/platform/android.ts). */
class Files(private val activity: Activity) {
  @JavascriptInterface
  fun hasAccess(): Boolean =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) Environment.isExternalStorageManager()
    else activity.checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED

  /** Android 11 and later have a settings page for "All files access"; earlier ones ask in a dialog. */
  @JavascriptInterface
  fun askAccess() = activity.runOnUiThread {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
      val app = Uri.parse("package:${activity.packageName}")
      activity.startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, app))
    } else {
      activity.requestPermissions(arrayOf(Manifest.permission.WRITE_EXTERNAL_STORAGE), 1)
    }
  }

  /** Opens a file in another app. Answers with what went wrong, or an empty string. */
  @JavascriptInterface
  fun open(path: String): String =
    try {
      val file = File(path)
      val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", file)
      val type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(file.extension.lowercase()) ?: "*/*"
      val view = Intent(Intent.ACTION_VIEW).setDataAndType(uri, type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      activity.startActivity(view)
      ""
    } catch (e: ActivityNotFoundException) {
      "No app on this phone can open this file."
    } catch (e: IllegalArgumentException) {
      "This file cannot be shared with another app."
    }
}
