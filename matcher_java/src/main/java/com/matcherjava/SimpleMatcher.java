package com.matcherjava;

import com.matcherjava.extensiontypes.PositionedMatch;
import com.matcherjava.extensiontypes.SimpleResult;
import java.io.IOException;
import java.io.Serializable;
import java.lang.ref.Cleaner;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Objects;

/**
 * High-level Java wrapper around the native simple matcher.
 *
 * <p>Implements {@link Serializable} so instances can be broadcast across Spark executors. On
 * deserialization the native matcher is reconstructed from the stored config bytes.
 */
public final class SimpleMatcher implements AutoCloseable, Serializable {

  private static final long serialVersionUID = 1L;
  private static final Cleaner CLEANER = Cleaner.create();

  private final byte[] configBytes;

  private transient long matcherPtr;
  private transient boolean closed;
  private transient Cleaner.Cleanable cleanable;

  /** Creates a matcher from serialized table bytes. */
  public SimpleMatcher(byte[] configBytes) {
    this.configBytes = Objects.requireNonNull(
      configBytes,
      "configBytes"
    ).clone();
    initNative();
  }

  private void initNative() {
    matcherPtr = MatcherJava.initSimpleMatcher(configBytes);
    if (matcherPtr == 0) {
      throw new RuntimeException("Failed to initialize SimpleMatcher");
    }
    long ptr = matcherPtr;
    cleanable = CLEANER.register(this, () ->
      MatcherJava.dropSimpleMatcher(ptr)
    );
    closed = false;
  }

  // --- Static text processing utilities ---

  /** Applies the text transformation pipeline and returns the result. */
  public static String textProcess(int processType, String text) {
    return MatcherJava.textProcess(processType, utf8Bytes(text));
  }

  /** Applies the transformation pipeline, returning all intermediate variants. */
  public static String[] reduceTextProcess(int processType, String text) {
    return MatcherJava.reduceTextProcess(processType, utf8Bytes(text));
  }

  // --- Query methods ---

  /** Returns whether the input text matches any configured rule. */
  public boolean isMatch(String text) {
    checkClosed();
    return MatcherJava.simpleMatcherIsMatch(matcherPtr, utf8Bytes(text));
  }

  /** Returns all matches for the input text. */
  public List<SimpleResult> process(String text) {
    checkClosed();
    SimpleResult[] results = MatcherJava.simpleMatcherProcess(
      matcherPtr,
      utf8Bytes(text)
    );
    return results == null ? null : Arrays.asList(results);
  }

  /** Returns any match for the input text, or null if nothing matches. */
  public SimpleResult findMatch(String text) {
    checkClosed();
    return MatcherJava.simpleMatcherFindMatch(matcherPtr, utf8Bytes(text));
  }

  /**
   * Returns the earliest original-text match as UTF-8 byte offsets, or null.
   *
   */
  public PositionedMatch findFirstMatch(String text) {
    checkClosed();
    return MatcherJava.simpleMatcherFindFirstMatch(matcherPtr, utf8Bytes(text));
  }

  // --- Batch methods ---

  /** Check multiple texts in a single native call. */
  public List<Boolean> batchIsMatch(List<String> texts) {
    checkClosed();
    byte[][] bytes = toBytesArray(texts);
    byte[] packed = packTexts(bytes);
    boolean[] results = packed == null
      ? MatcherJava.simpleMatcherBatchIsMatch(matcherPtr, bytes)
      : MatcherJava.simpleMatcherBatchIsMatchPacked(matcherPtr, packed);
    List<Boolean> list = new ArrayList<>(results.length);
    for (boolean b : results) {
      list.add(b);
    }
    return list;
  }

  /** Process multiple texts in a single native call. */
  public List<List<SimpleResult>> batchProcess(List<String> texts) {
    checkClosed();
    byte[][] bytes = toBytesArray(texts);
    byte[] packed = packTexts(bytes);
    SimpleResult[][] results = packed == null
      ? MatcherJava.simpleMatcherBatchProcess(matcherPtr, bytes)
      : MatcherJava.simpleMatcherBatchProcessPacked(matcherPtr, packed);
    if (results == null) {
      return null;
    }
    List<List<SimpleResult>> out = new ArrayList<>(results.length);
    for (SimpleResult[] inner : results) {
      out.add(Arrays.asList(inner));
    }
    return out;
  }

  /** Find any match for each text. Elements may be null when no match is found. */
  public List<SimpleResult> batchFindMatch(List<String> texts) {
    checkClosed();
    byte[][] bytes = toBytesArray(texts);
    byte[] packed = packTexts(bytes);
    SimpleResult[] results = packed == null
      ? MatcherJava.simpleMatcherBatchFindMatch(matcherPtr, bytes)
      : MatcherJava.simpleMatcherBatchFindMatchPacked(matcherPtr, packed);
    return results == null ? null : Arrays.asList(results);
  }

  // --- Lifecycle ---

  @Override
  public void close() {
    if (!closed) {
      cleanable.clean();
      matcherPtr = 0;
      closed = true;
    }
  }

  // --- Serialization ---

  @java.io.Serial
  private void writeObject(java.io.ObjectOutputStream out) throws IOException {
    out.defaultWriteObject();
  }

  @java.io.Serial
  private void readObject(java.io.ObjectInputStream in)
      throws IOException, ClassNotFoundException {
    in.defaultReadObject();
    initNative();
  }

  // --- Internal helpers ---

  private void checkClosed() {
    if (closed) {
      throw new IllegalStateException("SimpleMatcher is already closed");
    }
  }

  private static byte[] utf8Bytes(String text) {
    return Objects.requireNonNull(text, "text").getBytes(
      StandardCharsets.UTF_8
    );
  }

  // Bound the additional packed allocation and retain the original JNI path
  // for large batches. Each text has already been encoded exactly once.
  private static byte[] packTexts(byte[][] texts) {
    long size = 0;
    for (byte[] text : texts) {
      size += 4L + text.length;
      if (size > 1_048_576) {
        return null;
      }
    }
    byte[] packed = new byte[(int) size];
    int offset = 0;
    for (byte[] text : texts) {
      int len = text.length;
      packed[offset++] = (byte) (len >>> 24);
      packed[offset++] = (byte) (len >>> 16);
      packed[offset++] = (byte) (len >>> 8);
      packed[offset++] = (byte) len;
      System.arraycopy(text, 0, packed, offset, len);
      offset += len;
    }
    return packed;
  }

  private static byte[][] toBytesArray(List<String> texts) {
    byte[][] bytesArray = new byte[texts.size()][];
    for (int i = 0; i < texts.size(); i++) {
      bytesArray[i] = utf8Bytes(texts.get(i));
    }
    return bytesArray;
  }
}
