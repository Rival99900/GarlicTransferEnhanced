package com.garlictransfer.android.ui.screens

import androidx.annotation.DrawableRes
import android.content.Intent
import android.provider.Settings
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.TextButton
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import com.garlictransfer.android.upload.NetworkSteps
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import androidx.annotation.StringRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.garlictransfer.android.R
import com.garlictransfer.android.ui.components.SectionCard

/**
 * A beginner's guide, in the order a first transfer happens. Each step with a screen has a
 * screenshot where the numbered circles match the ①②③ of its text.
 */
private data class HelpStep(
    val number: String,
    @StringRes val title: Int,
    @StringRes val body: Int,
    @DrawableRes val image: Int? = null,
)

private val steps = listOf(
    HelpStep("1", R.string.help_need_title, R.string.help_need_body),
    HelpStep("2", R.string.help_find_title, R.string.help_find_body, R.drawable.help_find),
    HelpStep("3", R.string.help_browse_title, R.string.help_browse_body, R.drawable.help_browse),
    HelpStep("4", R.string.help_library_title, R.string.help_library_body, R.drawable.help_library),
    HelpStep("5", R.string.help_upload_title, R.string.help_upload_body, R.drawable.help_upload),
    HelpStep("?", R.string.help_trouble_title, R.string.help_trouble_body),
)

@Composable
fun HelpScreen() {
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item {
            SectionCard {
                Text(stringResource(R.string.help_title), style = MaterialTheme.typography.titleLarge)
                Text(
                    stringResource(R.string.help_intro),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        steps.forEach { step ->
            item(key = step.title) { HelpStepCard(step) }
        }
        // GarlicTransfer Enhanced 0.5.5 (A3): the network check in four steps.
        item(key = "network-check") { NetworkCheckCard() }
    }
}

@Composable
private fun NetworkCheckCard() {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var address by remember { mutableStateOf(KnownConsoles.load(context).firstOrNull().orEmpty()) }
    var results by remember { mutableStateOf<List<NetworkSteps.Step>>(emptyList()) }
    var checking by remember { mutableStateOf(false) }
    SectionCard {
        Text(stringResource(R.string.net_title), style = MaterialTheme.typography.titleMedium)
        Text(stringResource(R.string.net_intro), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        OutlinedTextField(
            value = address,
            onValueChange = { address = it.filter { char -> char.isDigit() || char == '.' }.take(15) },
            label = { Text(stringResource(R.string.net_ps5_ip)) },
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            modifier = Modifier.fillMaxWidth(),
        )
        Button(
            onClick = {
                checking = true
                scope.launch {
                    results = withContext(Dispatchers.IO) { NetworkSteps.run(context, address.ifBlank { null }) }
                    checking = false
                }
            },
            enabled = !checking,
            modifier = Modifier.fillMaxWidth(),
        ) { Text(stringResource(if (checking) R.string.net_checking else R.string.net_check)) }
        results.forEachIndexed { index, step -> NetworkStepRow(index + 1, step) }
    }
}

@Composable
private fun NetworkStepRow(number: Int, step: NetworkSteps.Step) {
    val context = LocalContext.current
    val color = when (step.state) {
        NetworkSteps.State.OK -> Color(0xFF2F9E6A)
        NetworkSteps.State.WARN -> Color(0xFFC98A1B)
        NetworkSteps.State.FAIL -> Color(0xFFD64545)
    }
    val state = stringResource(
        when (step.state) {
            NetworkSteps.State.OK -> R.string.net_state_ok
            NetworkSteps.State.WARN -> R.string.net_state_check
            NetworkSteps.State.FAIL -> R.string.net_state_problem
        },
    )
    Row(verticalAlignment = Alignment.Top) {
        Box(
            modifier = Modifier.size(28.dp).clip(CircleShape).background(color),
            contentAlignment = Alignment.Center,
        ) { Text(number.toString(), style = MaterialTheme.typography.labelLarge, color = Color.White) }
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text("${stringResource(step.title)} · $state", style = MaterialTheme.typography.titleSmall)
            Text(
                stringResource(step.text, *step.args.toTypedArray()),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            if (step.action == NetworkSteps.Action.VPN_SETTINGS) {
                TextButton(onClick = {
                    runCatching { context.startActivity(Intent(Settings.ACTION_VPN_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
                }) { Text(stringResource(R.string.net_vpn_settings)) }
            }
        }
    }
}

@Composable
private fun HelpStepCard(step: HelpStep) {
    SectionCard {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .clip(CircleShape)
                    .background(MaterialTheme.colorScheme.primaryContainer),
                contentAlignment = Alignment.Center,
            ) {
                Text(step.number, style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.onPrimaryContainer)
            }
            Spacer(Modifier.width(12.dp))
            Text(stringResource(step.title), style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
        }
        Text(stringResource(step.body), style = MaterialTheme.typography.bodyMedium)
        step.image?.let { image ->
            Box(modifier = Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                Image(
                    painter = painterResource(image),
                    contentDescription = stringResource(step.title),
                    contentScale = ContentScale.FillWidth,
                    modifier = Modifier
                        .widthIn(max = 320.dp)
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .border(1.dp, MaterialTheme.colorScheme.outlineVariant, RoundedCornerShape(14.dp)),
                )
            }
        }
    }
}
