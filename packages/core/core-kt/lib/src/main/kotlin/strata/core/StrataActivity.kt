package strata.core


import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.appcompat.app.AppCompatActivity

class StrataActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        render(intent.getStringExtra(INTENT_EXTRA_URL))
    }

    private fun render(url: String?) {
        // TODO: render lynx view here
    }

    companion object {
        private const val TAG = "StrataActivity"
        private const val INTENT_EXTRA_URL = "url"

        fun start(context: Context, url: String) {
            val intent = Intent(context, StrataActivity::class.java)
            intent.putExtra(INTENT_EXTRA_URL, url)
            context.startActivity(intent)
        }
    }
}
