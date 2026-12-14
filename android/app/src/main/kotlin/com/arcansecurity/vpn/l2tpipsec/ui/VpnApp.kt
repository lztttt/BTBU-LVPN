package com.arcansecurity.vpn.l2tpipsec.ui

import android.content.Intent
import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.automirrored.filled.OpenInNew
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Code
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.PowerSettingsNew
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.arcansecurity.vpn.l2tpipsec.R
import com.arcansecurity.vpn.l2tpipsec.core.tunnel.TunnelErrorKind
import com.arcansecurity.vpn.l2tpipsec.core.tunnel.TunnelState
import com.arcansecurity.vpn.l2tpipsec.data.ProfileStoreState
import com.arcansecurity.vpn.l2tpipsec.service.VpnFailure
import kotlinx.coroutines.delay

private const val SELF_SERVICE_URL = "https://self.btbu.edu.cn"
private const val GITHUB_URL = "https://github.com/lztttt/BTBU-LVPN"
private const val UPSTREAM_URL = "https://github.com/Flo354/L2TP-IPSec-VPN-for-Android"

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun VpnApp(
    controller: VpnController,
    onConnect: () -> Unit,
    onConnectWithOtp: (String) -> Unit,
    onDisconnect: () -> Unit,
    onExit: () -> Unit,
) {
    val context = LocalContext.current
    val storeState by controller.storeState.collectAsState()
    val profiles by controller.profiles.collectAsState()
    val activeProfileId by controller.activeProfileId.collectAsState()
    val hasPassword by controller.hasPassword.collectAsState()
    val saving by controller.saving.collectAsState()
    val message by controller.message.collectAsState()

    val state by controller.status.state.collectAsState()
    val failure by controller.status.failure.collectAsState()
    val connectedSince by controller.status.connectedSinceMs.collectAsState()
    val awaitingOtp by controller.status.awaitingOtp.collectAsState()

    val activeProfile = profiles.firstOrNull { it.id == activeProfileId } ?: profiles.firstOrNull()

    var logsVisible by remember { mutableStateOf(false) }
    var settingsOpen by remember { mutableStateOf(false) }
    var otpText by remember { mutableStateOf("") }
    var hintText by remember { mutableStateOf<String?>(null) }
    var hintIsError by remember { mutableStateOf(false) }

    var serverInput by remember { mutableStateOf("lvpn.btbu.edu.cn") }
    var userInput by remember { mutableStateOf("") }
    var passInput by remember { mutableStateOf("") }
    var pskInput by remember { mutableStateOf("") }
    var showPass by remember { mutableStateOf(false) }

    LaunchedEffect(activeProfile?.id, activeProfile?.server, activeProfile?.username, hasPassword, storeState) {
        if (activeProfile != null) {
            serverInput = activeProfile.server.ifBlank { "lvpn.btbu.edu.cn" }
            userInput = activeProfile.username
            if (storeState == ProfileStoreState.READY && (activeProfile.username.isBlank() || !hasPassword)) {
                settingsOpen = true
            }
        }
    }

    LaunchedEffect(message) {
        message?.let {
            hintText = it
            hintIsError = true
            if (activeProfile?.username.isNullOrBlank() || !hasPassword) {
                settingsOpen = true
            }
            controller.consumeMessage()
        }
    }

    LaunchedEffect(awaitingOtp, failure) {
        if (awaitingOtp) {
            otpText = ""
            hintText = failure?.message ?: "已发送短信，请输入 6 位验证码"
            hintIsError = failure != null
        } else if (failure != null) {
            hintText = formatFailure(failure!!)
            hintIsError = true
        } else if (state == TunnelState.CONNECTED) {
            hintText = null
        }
    }

    var nowMs by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(state, connectedSince) {
        if (state == TunnelState.CONNECTED && connectedSince > 0L) {
            while (true) {
                nowMs = System.currentTimeMillis()
                delay(1000L)
            }
        }
    }
    val durationText = remember(state, connectedSince, nowMs) {
        if (state == TunnelState.CONNECTED && connectedSince > 0L) {
            val sec = ((nowMs - connectedSince) / 1000L).coerceAtLeast(0L)
            "%02d:%02d:%02d".format(sec / 3600, (sec % 3600) / 60, sec % 60)
        } else {
            "00:00:00"
        }
    }

    BackHandler(enabled = true) {
        if (settingsOpen) settingsOpen = false else onExit()
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Image(
                            painter = painterResource(R.drawable.ic_btbu_shield),
                            contentDescription = null,
                            modifier = Modifier.size(24.dp),
                        )
                        Spacer(Modifier.width(10.dp))
                        Column {
                            Text(
                                text = "BTBU LVPN",
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.Bold,
                            )
                            Text(
                                text = activeProfile?.server?.ifBlank { "lvpn.btbu.edu.cn" } ?: "lvpn.btbu.edu.cn",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                },
                actions = {
                    IconButton(onClick = { logsVisible = true }) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Filled.List,
                            contentDescription = "运行日志",
                        )
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.background,
                ),
            )
        },
        containerColor = MaterialTheme.colorScheme.background,
    ) { padding ->
        if (storeState == ProfileStoreState.LOADING) {
            Box(
                modifier = Modifier.fillMaxSize().padding(padding),
                contentAlignment = Alignment.Center,
            ) {
                CircularProgressIndicator()
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding)
                    .imePadding()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                // 1. Hero 状态与连接卡片
                val (statusLabel, targetDotColor) = statusPresentation(state, awaitingOtp)
                val dotColor by animateColorAsState(targetDotColor, label = "dot")
                val isBusy = state != TunnelState.IDLE &&
                    state != TunnelState.CONNECTED &&
                    state != TunnelState.FAILED

                ElevatedCard(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(24.dp),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 20.dp, vertical = 28.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        // 状态胶囊
                        Surface(
                            color = dotColor.copy(alpha = 0.12f),
                            shape = RoundedCornerShape(50),
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(8.dp)
                                        .clip(CircleShape)
                                        .background(dotColor),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    text = statusLabel,
                                    style = MaterialTheme.typography.labelLarge,
                                    color = dotColor,
                                    fontWeight = FontWeight.SemiBold,
                                )
                            }
                        }

                        Spacer(Modifier.height(14.dp))

                        // 连接时长
                        Text(
                            text = durationText,
                            fontFamily = FontFamily.Monospace,
                            fontSize = 30.sp,
                            fontWeight = FontWeight.SemiBold,
                            letterSpacing = 1.sp,
                            color = if (state == TunnelState.CONNECTED) {
                                MaterialTheme.colorScheme.onSurface
                            } else {
                                MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f)
                            },
                        )

                        Spacer(Modifier.height(22.dp))

                        // 大圆形主按钮 / 内嵌验证码输入
                        AnimatedContent(targetState = awaitingOtp, label = "action") { otpMode ->
                            if (otpMode) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    OutlinedTextField(
                                        value = otpText,
                                        onValueChange = { if (it.length <= 8) otpText = it },
                                        placeholder = { Text("输入 6 位短信验证码", fontSize = 14.sp) },
                                        singleLine = true,
                                        keyboardOptions = KeyboardOptions(
                                            keyboardType = KeyboardType.Number,
                                            imeAction = ImeAction.Done,
                                        ),
                                        keyboardActions = KeyboardActions(
                                            onDone = {
                                                if (otpText.isNotBlank() && !isBusy) {
                                                    onConnectWithOtp(otpText)
                                                }
                                            },
                                        ),
                                        shape = RoundedCornerShape(14.dp),
                                        modifier = Modifier.weight(1f),
                                    )
                                    Button(
                                        onClick = { onConnectWithOtp(otpText) },
                                        enabled = otpText.isNotBlank() && !isBusy,
                                        shape = RoundedCornerShape(14.dp),
                                        contentPadding = PaddingValues(horizontal = 18.dp),
                                        modifier = Modifier.height(54.dp),
                                    ) {
                                        Text("确认", fontWeight = FontWeight.SemiBold)
                                    }
                                    OutlinedButton(
                                        onClick = {
                                            controller.status.cancelOtp()
                                            hintText = null
                                        },
                                        enabled = !isBusy,
                                        shape = RoundedCornerShape(14.dp),
                                        contentPadding = PaddingValues(0.dp),
                                        modifier = Modifier.size(50.dp, 54.dp),
                                    ) {
                                        Icon(Icons.Filled.Close, contentDescription = "取消", modifier = Modifier.size(18.dp))
                                    }
                                }
                            } else {
                                val isConnected = state == TunnelState.CONNECTED
                                val btnColor by animateColorAsState(
                                    targetValue = when {
                                        isConnected -> MaterialTheme.colorScheme.error
                                        isBusy -> Color(0xFFED6C02)
                                        else -> Color(0xFF1F6AA5)
                                    },
                                    label = "btnColor",
                                )
                                Box(
                                    contentAlignment = Alignment.Center,
                                    modifier = Modifier
                                        .size(168.dp)
                                        .clip(CircleShape)
                                        .background(btnColor.copy(alpha = 0.12f)),
                                ) {
                                    Button(
                                        onClick = {
                                            hintText = null
                                            if (isConnected || isBusy) onDisconnect() else onConnect()
                                        },
                                        colors = ButtonDefaults.buttonColors(containerColor = btnColor),
                                        shape = CircleShape,
                                        contentPadding = PaddingValues(0.dp),
                                        modifier = Modifier.size(144.dp),
                                    ) {
                                        Column(
                                            horizontalAlignment = Alignment.CenterHorizontally,
                                            verticalArrangement = Arrangement.Center,
                                        ) {
                                            Icon(
                                                imageVector = Icons.Filled.PowerSettingsNew,
                                                contentDescription = null,
                                                modifier = Modifier.size(38.dp),
                                            )
                                            Spacer(Modifier.height(6.dp))
                                            Text(
                                                text = when {
                                                    isConnected -> "断开连接"
                                                    isBusy -> "取消连接"
                                                    else -> "连接 VPN"
                                                },
                                                fontSize = 15.sp,
                                                fontWeight = FontWeight.SemiBold,
                                            )
                                        }
                                    }
                                }
                            }
                        }

                        AnimatedVisibility(visible = !hintText.isNullOrBlank()) {
                            Text(
                                text = hintText.orEmpty(),
                                style = MaterialTheme.typography.bodySmall,
                                textAlign = TextAlign.Center,
                                color = if (hintIsError) {
                                    MaterialTheme.colorScheme.error
                                } else {
                                    Color(0xFF2E7D32)
                                },
                                modifier = Modifier.padding(top = 14.dp),
                            )
                        }
                    }
                }

                // 2. 账号与参数设置卡片（可折叠）
                OutlinedCard(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(20.dp),
                ) {
                    Column(modifier = Modifier.fillMaxWidth()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { settingsOpen = !settingsOpen }
                                .padding(horizontal = 18.dp, vertical = 15.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(
                                imageVector = Icons.Filled.Person,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(20.dp),
                            )
                            Spacer(Modifier.width(12.dp))
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = "账号设置",
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.SemiBold,
                                )
                                val subtitle = if (!activeProfile?.username.isNullOrBlank() && hasPassword) {
                                    "当前学号：${activeProfile?.username}（密码已加密保存）"
                                } else {
                                    "点击填写校园网统一身份认证账号"
                                }
                                Text(
                                    text = subtitle,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            Icon(
                                imageVector = if (settingsOpen) Icons.Filled.ExpandLess else Icons.Filled.ExpandMore,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }

                        AnimatedVisibility(visible = settingsOpen) {
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(start = 16.dp, end = 16.dp, bottom = 16.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                OutlinedTextField(
                                    value = userInput,
                                    onValueChange = { userInput = it },
                                    label = { Text("学号 / 工号") },
                                    placeholder = { Text("校园网统一身份认证账号") },
                                    singleLine = true,
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                OutlinedTextField(
                                    value = passInput,
                                    onValueChange = { passInput = it },
                                    label = {
                                        Text(if (hasPassword) "统一密码（留空则不修改）" else "统一身份认证密码")
                                    },
                                    placeholder = { Text(if (hasPassword) "••••••••" else "请输入密码") },
                                    singleLine = true,
                                    visualTransformation = if (showPass) {
                                        VisualTransformation.None
                                    } else {
                                        PasswordVisualTransformation()
                                    },
                                    trailingIcon = {
                                        IconButton(onClick = { showPass = !showPass }) {
                                            Icon(
                                                imageVector = if (showPass) Icons.Filled.VisibilityOff else Icons.Filled.Visibility,
                                                contentDescription = null,
                                            )
                                        }
                                    },
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                OutlinedTextField(
                                    value = serverInput,
                                    onValueChange = { serverInput = it },
                                    label = { Text("服务器") },
                                    placeholder = { Text("lvpn.btbu.edu.cn") },
                                    singleLine = true,
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                OutlinedTextField(
                                    value = pskInput,
                                    onValueChange = { pskInput = it },
                                    label = { Text("预共享密钥（默认 BTBU，留空不变）") },
                                    placeholder = { Text("BTBU") },
                                    singleLine = true,
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                Button(
                                    onClick = {
                                        val pwChars = if (passInput.isNotEmpty()) passInput.toCharArray() else null
                                        val pskChars = if (pskInput.isNotBlank()) pskInput.trim().toCharArray() else null
                                        controller.saveBtbuSettings(
                                            server = serverInput,
                                            username = userInput,
                                            password = pwChars,
                                            psk = pskChars,
                                        ) { ok, msg ->
                                            hintText = msg
                                            hintIsError = !ok
                                            if (ok) {
                                                passInput = ""
                                                pskInput = ""
                                                settingsOpen = false
                                            }
                                        }
                                    },
                                    enabled = !saving,
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(46.dp),
                                ) {
                                    Text(if (saving) "保存中..." else "保存设置", fontWeight = FontWeight.Medium)
                                }
                            }
                        }
                    }
                }

                // 3. 底部快捷入口（校园网服务 + GitHub）
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    OutlinedCard(
                        onClick = {
                            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(SELF_SERVICE_URL)))
                        },
                        shape = RoundedCornerShape(16.dp),
                        modifier = Modifier.weight(1f),
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 14.dp, vertical = 14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(
                                imageVector = Icons.Filled.Public,
                                contentDescription = null,
                                tint = Color(0xFF1F6AA5),
                                modifier = Modifier.size(18.dp),
                            )
                            Spacer(Modifier.width(8.dp))
                            Text(
                                text = "校园网服务",
                                style = MaterialTheme.typography.labelLarge,
                                modifier = Modifier.weight(1f),
                            )
                            Icon(
                                imageVector = Icons.AutoMirrored.Filled.OpenInNew,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(14.dp),
                            )
                        }
                    }
                    OutlinedCard(
                        onClick = {
                            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(GITHUB_URL)))
                        },
                        shape = RoundedCornerShape(16.dp),
                        modifier = Modifier.weight(1f),
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 14.dp, vertical = 14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(
                                imageVector = Icons.Filled.Code,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(18.dp),
                            )
                            Spacer(Modifier.width(8.dp))
                            Text(
                                text = "GitHub",
                                style = MaterialTheme.typography.labelLarge,
                                modifier = Modifier.weight(1f),
                            )
                            Icon(
                                imageVector = Icons.AutoMirrored.Filled.OpenInNew,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(14.dp),
                            )
                        }
                    }
                }

                Text(
                    text = "致谢：协议栈基于 Flo354/L2TP-IPSec-VPN-for-Android (MIT)",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.72f),
                    textAlign = TextAlign.Center,
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(8.dp))
                        .clickable {
                            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(UPSTREAM_URL)))
                        }
                        .padding(vertical = 4.dp),
                )
            }
        }

        if (logsVisible) {
            LogsSheet(
                logger = controller.logger,
                onDismiss = { logsVisible = false },
            )
        }
    }
}

private fun statusPresentation(state: TunnelState, awaitingOtp: Boolean): Pair<String, Color> {
    if (awaitingOtp) return "等待验证码" to Color(0xFFED6C02)
    return when (state) {
        TunnelState.IDLE -> "未连接" to Color(0xFF8E8E93)
        TunnelState.RESOLVING -> "解析服务器..." to Color(0xFF1F6AA5)
        TunnelState.IKE_PHASE1, TunnelState.IKE_PHASE2 -> "IPsec 协商中..." to Color(0xFF1F6AA5)
        TunnelState.L2TP_TUNNEL, TunnelState.L2TP_SESSION, TunnelState.PPP_NEGOTIATION -> "正在触发认证..." to Color(0xFF1F6AA5)
        TunnelState.CONNECTED -> "已连接" to Color(0xFF2E7D32)
        TunnelState.RECONNECTING -> "正在重连..." to Color(0xFFED6C02)
        TunnelState.DISCONNECTING -> "正在断开..." to Color(0xFFED6C02)
        TunnelState.FAILED -> "连接失败" to Color(0xFFD32F2F)
    }
}

private fun formatFailure(failure: VpnFailure): String = when (failure.kind) {
    TunnelErrorKind.DNS_FAILURE -> "无法访问 LVPN 服务器，请检查网络或确认是否已连接校园网"
    TunnelErrorKind.NETWORK_UNREACHABLE -> "当前网络不可达，请检查网络连接"
    TunnelErrorKind.IKE_NO_RESPONSE -> "服务器无响应，当前网络可能限制了 UDP 500/4500 端口"
    TunnelErrorKind.IKE_PROPOSAL_REJECTED -> "IPsec 加密提议被拒绝，可检查服务器/密钥设置"
    TunnelErrorKind.IKE_AUTH_FAILED -> "预共享密钥（PSK）认证失败，请确认是否为 BTBU"
    TunnelErrorKind.PPP_AUTH_FAILED -> failure.message
    else -> failure.message
}
