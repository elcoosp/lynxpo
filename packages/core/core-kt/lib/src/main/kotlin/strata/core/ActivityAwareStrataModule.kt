package strata.core

import android.app.Activity
import android.content.Context
import java.lang.ref.WeakReference

/**
 * Interface to be implemented by modules that need access to the current activity
 */
interface ActivityAware {
    fun <T>withActivity(block: (Activity) -> T) 
}

/**
 * Extension of StrataModule that optionally provides access to the current activity
 */
abstract class ActivityAwareStrataModule(context: Context) : StrataModule(context), ActivityAware {
    
    /**
     * Execute a block of code if an activity is available
     * @param block The code to execute with the activity
     */
    override fun <T>withActivity(block: (Activity) -> T) {
        StrataActivityManager.getCurrentActivity()?.let { it ->
            block(it)
        }
    }
}