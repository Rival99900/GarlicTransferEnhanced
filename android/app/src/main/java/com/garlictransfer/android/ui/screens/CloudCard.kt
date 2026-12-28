package com.garlictransfer.android.ui.screens

import android.app.Application
import android.net.Uri
import android.text.format.DateUtils
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.garlictransfer.android.R
import com.garlictransfer.android.db.AndroidSqlDbFactory
import com.garlictransfer.android.session.Profiles
import com.garlictransfer.android.session.TransferKeepAlive
import com.garlictransfer.android.settings.AppSettings
import com.garlictransfer.android.ui.components.ConfirmDialog
import com.garlictransfer.android.ui.components.SectionCard
import com.garlictransfer.android.ui.components.formatBytes
import com.garlictransfer.core.Titles
import com.garlictransfer.core.cloud.CloudBackup
import com.garlictransfer.core.cloud.CloudBundle
import com.garlictransfer.core.cloud.CloudClient
import com.garlictransfer.core.cloud.CloudState
import com.garlictransfer.core.localsaves.LocalEntry
import com.garlictransfer.core.localsaves.LocalSaves
import com.garlictransfer.core.metadata.Metadata
import java.io.File
import java.time.Instant
import java.time.OffsetDateTime
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

data class CloudUiState(
    val cloud: CloudState = CloudState.Loading,
    /** What is going on: a text with the percentage. */
    val work: Int? = null,
    val percent: Int = 0,
    val message: String? = null,
)

/** The cloud backups of GarlicSaves in the Library: list, send, put back, save to the phone, delete. */
class CloudViewModel(application: Application) : AndroidViewModel(application) {
    var ui by mutableStateOf(CloudUiState())
        private set
    private val lock = Any()
    private val cancelled = AtomicBoolean()

    private fun update(change: (CloudUiState) -> CloudUiState) {
        synchronized(lock) { ui = change(ui) }
    }

    fun refresh() {
        viewModelScope.launch(Dispatchers.IO) { load() }
    }

    private fun load() {
        val settings = AppSettings.load(getApplication())
        val state = CloudClient.state(settings.serverUrl, settings.workerKey, settings.installationId)
        update { it.copy(cloud = state) }
    }

    private fun run(label: Int, done: Int, work: (CloudClient, File) -> String?) {
        val context = getApplication<Application>()
        synchronized(lock) {
            if (ui.work != null) return
            ui = ui.copy(work = label, percent = 0)
        }
        cancelled.set(false)
        TransferKeepAlive.start(context, context.getString(R.string.cloud_title))
        viewModelScope.launch(Dispatchers.IO) {
            val folder = File(context.cacheDir, "cloud").apply { deleteRecursively(); mkdirs() }
            val message = try {
                val settings = AppSettings.load(context)
                val client = CloudClient.of(settings.serverUrl, settings.workerKey, settings.installationId)
                    ?: throw IllegalStateException(context.getString(R.string.cloud_sign_in))
                work(client, folder) ?: context.getString(done)
            } catch (failure: Exception) {
                if (cancelled.get()) null else failure.message ?: failure.javaClass.simpleName
            } finally {
                folder.deleteRecursively()
                TransferKeepAlive.stop(context)
            }
            load()
            update { it.copy(work = null, message = message) }
        }
    }

    private fun progress(percent: Int) = update { it.copy(percent = percent) }

    private fun accounts(profile: String): Map<String, String> {
        val db = AndroidSqlDbFactory.open(Profiles.metadata(getApplication(), profile))
        return try { Metadata.readAccounts(db) } finally { db.close() }
    }

    private fun files(profile: String, entry: LocalEntry): List<File> {
        val folder = Profiles.dir(getApplication(), profile)
        return entry.files.map { file ->
            listOf(File(folder, "${entry.id}/${file.file}"), File(folder, file.file)).firstOrNull(File::isFile)
                ?: throw IllegalStateException("${file.file} is missing")
        }
    }

    fun upload(profile: String, entry: LocalEntry) {
        val context = getApplication<Application>()
        run(R.string.cloud_sending, R.string.cloud_sent) { client, folder ->
            val account = accounts(profile)[entry.owner.lowercase()] ?: throw IllegalStateException(context.getString(R.string.cloud_no_account))
            val bundle = File(folder, "upload.gsbackup")
            CloudBundle.pack(account, entry.title, files(profile, entry), bundle, cancelled::get)
            client.upload(bundle, CloudBundle.backupName(entry.title), entry.title, cancelled::get, ::progress)
            null
        }
    }

    /** Puts the saves back in the Library, over the ones of the same game, user and name. */
    fun restore(backup: CloudBackup) {
        val context = getApplication<Application>()
        run(R.string.cloud_receiving, R.string.cloud_restored) { client, folder ->
            val profiles = Profiles.available(context).associateWith { runCatching { accounts(it) }.getOrDefault(emptyMap()) }
            val bundle = File(folder, "download.gsbackup")
            bundle.outputStream().use { client.download(backup, it, cancelled::get, ::progress) }
            val (account, saves) = CloudBundle.unpack(profiles.values.flatMap { it.values }.distinct(), backup.title, bundle, File(folder, "saves"), cancelled::get)
            var placed = 0
            for ((profile, users) in profiles) {
                val assets = Profiles.dir(context, profile)
                for (entry in runCatching { LocalSaves.inventory(assets) }.getOrDefault(emptyList())) {
                    if (entry.title != backup.title || users[entry.owner.lowercase()] != account) continue
                    for (save in saves) {
                        if (entry.files.none { it.file == save.name }) continue
                        LocalSaves.import(assets, entry.id, save.name, save)
                        placed++
                    }
                }
            }
            if (placed == 0) throw IllegalStateException(context.getString(R.string.cloud_no_place))
            null
        }
    }

    fun save(backup: CloudBackup, target: Uri) {
        val context = getApplication<Application>()
        run(R.string.cloud_receiving, R.string.library_exported) { client, _ ->
            context.contentResolver.openOutputStream(target)?.use { client.download(backup, it, cancelled::get, ::progress) }
                ?: throw IllegalStateException("could not write to the chosen folder")
            null
        }
    }

    fun delete(backup: CloudBackup) {
        run(R.string.cloud_title, R.string.cloud_deleted) { client, _ -> client.delete(backup.id); null }
    }

    fun stop() = cancelled.set(true)

    fun consumeMessage() = update { it.copy(message = null) }
}

private fun time(created: String): String = runCatching {
    val at = runCatching { Instant.parse(created) }.getOrElse { OffsetDateTime.parse(created).toInstant() }
    DateUtils.getRelativeTimeSpanString(at.toEpochMilli(), System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS).toString()
}.getOrDefault("")

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun CloudCard(vm: CloudViewModel, onSettings: () -> Unit, onRestored: () -> Unit) {
    val ui = vm.ui
    val links = LocalUriHandler.current
    var deleting by rememberSaveable { mutableStateOf<String?>(null) }
    var restoring by rememberSaveable { mutableStateOf<String?>(null) }
    var saving by rememberSaveable { mutableStateOf<String?>(null) }
    val backups = (ui.cloud as? CloudState.Ready)?.backups.orEmpty().filter { it.ready }
    val saver = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { uri ->
        val backup = backups.find { it.id == saving }
        saving = null
        if (uri != null && backup != null) vm.save(backup, uri)
    }
    LaunchedEffect(Unit) { vm.refresh() }
    LaunchedEffect(ui.work) { if (ui.work == null) onRestored() }

    backups.find { it.id == deleting }?.let { backup ->
        ConfirmDialog(
            title = Titles.label(backup.title).ifEmpty { backup.name }, body = stringResource(R.string.cloud_delete_body),
            confirmLabel = stringResource(R.string.cloud_delete), onConfirm = { deleting = null; vm.delete(backup) }, onDismiss = { deleting = null },
        )
    }
    backups.find { it.id == restoring }?.let { backup ->
        ConfirmDialog(
            title = Titles.label(backup.title), body = stringResource(R.string.cloud_restore_body, Titles.name(backup.title) ?: backup.title),
            confirmLabel = stringResource(R.string.cloud_restore), onConfirm = { restoring = null; vm.restore(backup) }, onDismiss = { restoring = null },
        )
    }

    SectionCard {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(stringResource(R.string.cloud_title), style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
            IconButton(onClick = vm::refresh, enabled = ui.work == null) { Icon(Icons.Outlined.Refresh, contentDescription = stringResource(R.string.cloud_refresh)) }
        }
        ui.work?.let { label ->
            Text(stringResource(label, ui.percent), style = MaterialTheme.typography.bodyMedium)
            LinearProgressIndicator(progress = { ui.percent / 100f }, modifier = Modifier.fillMaxWidth())
            OutlinedButton(onClick = vm::stop, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.cancel)) }
        }
        val plans = { links.openUri("https://garlicsaves.com/plans/priority") }
        when (val cloud = ui.cloud) {
            CloudState.Loading -> Reason(R.string.cloud_loading)
            CloudState.SignedOut -> Reason(R.string.cloud_sign_in, null, R.string.settings_authorize, onSettings)
            CloudState.OtherServer -> Reason(R.string.cloud_other_server)
            CloudState.Missing -> Reason(R.string.cloud_missing, null, R.string.cloud_plans, plans)
            is CloudState.Refused -> Reason(R.string.cloud_refused, cloud.message, R.string.settings_authorize_again, onSettings)
            is CloudState.Failed -> Reason(R.string.cloud_failed, cloud.message)
            is CloudState.Ready -> {
                if (!cloud.member) Reason(R.string.cloud_offer, null, R.string.cloud_plans, plans)
                if (cloud.member || backups.isNotEmpty()) {
                    Text(stringResource(R.string.cloud_space, "%.2f".format(cloud.used / 1e9)), style = MaterialTheme.typography.bodyMedium)
                    LinearProgressIndicator(progress = { (cloud.used.toFloat() / CloudBundle.MAX).coerceIn(0f, 1f) }, modifier = Modifier.fillMaxWidth())
                    if (backups.isEmpty()) Reason(R.string.cloud_empty)
                }
                for ((title, list) in backups.sortedByDescending { it.created }.groupBy { it.title }) {
                    HorizontalDivider()
                    Text(if (title.isEmpty()) list.first().name else Titles.label(title), style = MaterialTheme.typography.titleSmall)
                    for (backup in list) {
                        Column(modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text(
                                    listOf(time(backup.created), formatBytes(backup.size)).filter(String::isNotEmpty).joinToString(" · "),
                                    style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.weight(1f),
                                )
                                IconButton(onClick = { deleting = backup.id }, enabled = ui.work == null) {
                                    Icon(Icons.Outlined.Delete, contentDescription = stringResource(R.string.cloud_delete), tint = MaterialTheme.colorScheme.error)
                                }
                            }
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                if (backup.restorable) TextButton(onClick = { restoring = backup.id }, enabled = ui.work == null) { Text(stringResource(R.string.cloud_restore)) }
                                TextButton(onClick = { saving = backup.id; saver.launch(backup.name) }, enabled = ui.work == null) { Text(stringResource(R.string.cloud_download)) }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Reason(text: Int, detail: String? = null, action: Int? = null, onAction: () -> Unit = {}) {
    Text(
        listOfNotNull(stringResource(text), detail?.takeIf(String::isNotBlank)).joinToString(" "),
        style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    if (action != null) OutlinedButton(onClick = onAction, modifier = Modifier.fillMaxWidth()) { Text(stringResource(action)) }
}
