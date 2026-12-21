package com.matcherjava;

import com.matcherjava.extensiontypes.Rule;

/** JNI entry points. */
final class MatcherJava {
  static {
    System.loadLibrary("matcher_java");
  }

  private MatcherJava() {}

  // Wire order must match Operation in the JNI library.
  enum Operation {
    FIND_ANY, MATCH_IDS, FIND, FIND_ALL
  }

  static native long create(byte[] table);

  static native long createRules(byte[] rules);

  static native void destroy(long pointer);

  static native byte[] serialize(long pointer);

  static native boolean isMatch(long pointer, byte[] text);

  static native boolean[] batchIsMatch(long pointer, byte[][] texts);

  static native long[] query(long pointer, byte[] text, int operation);

  static native long[][] batchQuery(long pointer, byte[][] texts, int operation);

  static native boolean[] batchIsMatchPacked(long pointer, byte[] texts);

  static native long[][] batchQueryPacked(long pointer, byte[] texts, int operation);

  static native long[] batchFindAny(long pointer, byte[][] texts);

  static native long[] batchFindAnyPacked(long pointer, byte[] texts);

  static native Rule rule(long pointer, long id);
}
