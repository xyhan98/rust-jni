package org.xyhan98.utils;

import java.io.File;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;

public class LibraryUtil {

    public static void loadLibrary() {
        try {
            InputStream dylibStream = LibraryUtil.class.getResourceAsStream("/librust.dylib");

            File tempDylib = File.createTempFile("librust", ".dylib");
            tempDylib.deleteOnExit();

            Files.copy(dylibStream, tempDylib.toPath(), StandardCopyOption.REPLACE_EXISTING);
            System.load(tempDylib.getAbsolutePath());
        } catch (Exception e) {
            throw new RuntimeException("Failed to load native library", e);
        }
    }
}
