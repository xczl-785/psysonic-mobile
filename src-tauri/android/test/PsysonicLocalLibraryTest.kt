package dev.psysonic.player

import android.content.Context
import java.lang.reflect.Modifier
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PsysonicLocalLibraryTest {
    @Test
    fun rustBridgePublishesExactStaticJvmSignatures() {
        val bridge = PsysonicLocalLibrary::class.java
        val list = bridge.getDeclaredMethod("list", Context::class.java, String::class.java)
        val open = bridge.getDeclaredMethod("open", Context::class.java, String::class.java, String::class.java)
        assertTrue(Modifier.isStatic(list.modifiers))
        assertTrue(Modifier.isStatic(open.modifiers))
        assertEquals(String::class.java, list.returnType)
        assertEquals(Int::class.javaPrimitiveType, open.returnType)
    }
}
