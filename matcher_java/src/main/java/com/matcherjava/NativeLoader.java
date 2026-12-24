package com.matcherjava;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;

/** Loads the JNI library bundled for the current JVM, or a local development build. */
final class NativeLoader {
  private NativeLoader() {}

  static void load() {
    String override = System.getProperty("matcher.native.path");
    if (override != null) {
      System.load(override);
      return;
    }
    String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
    if (os.startsWith("windows")) {
      os = "windows";
    } else if (os.startsWith("mac")) {
      os = "macos";
    }
    String arch = switch (System.getProperty("os.arch")) {
      case "amd64", "x86_64" -> "x86_64";
      case "arm64", "aarch64" -> "aarch64";
      default -> System.getProperty("os.arch");
    };
    String file = System.mapLibraryName("matcher_java");
    String resource = "/META-INF/native/" + os + "-" + arch + "/" + file;
    try (var stream = NativeLoader.class.getResourceAsStream(resource)) {
      if (stream == null) {
        System.loadLibrary("matcher_java");
        return;
      }
      Path directory = Files.createTempDirectory("matcher-");
      directory.toFile().deleteOnExit();
      Path library = directory.resolve(file);
      library.toFile().deleteOnExit();
      Files.copy(stream, library);
      System.load(library.toString());
    } catch (IOException e) {
      throw new ExceptionInInitializerError(e);
    }
  }
}
