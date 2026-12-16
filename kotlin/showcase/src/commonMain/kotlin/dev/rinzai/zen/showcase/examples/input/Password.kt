package dev.rinzai.zen.showcase.examples.input

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.unit.dp
import dev.rinzai.zen.input.Input
import dev.rinzai.zen.input.InputType

@Composable
fun Password() {
    var email by remember { mutableStateOf("") }
    var password by remember { mutableStateOf("") }
    Column(Modifier.width(288.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Input(email, { email = it }, label = "Email", type = InputType.Email, autoComplete = ContentType.EmailAddress, placeholder = "you@example.com")
        Input(password, { password = it }, label = "Password", type = InputType.Password, autoComplete = ContentType.Password, placeholder = "Password")
    }
}
