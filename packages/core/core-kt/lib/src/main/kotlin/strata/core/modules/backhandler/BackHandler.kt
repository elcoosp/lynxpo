package strata.core.modules.backhandler

import android.content.Context
import com.lynx.jsbridge.LynxMethod
import strata.core.StrataModule

class BackHandlerModule(private val context: Context) : StrataModule(context) {
    init {}
    @LynxMethod fun test() = 0
}
