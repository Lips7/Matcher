package com.matcherjava;

import com.matcherjava.MatcherJava.Operation;
import com.matcherjava.extensiontypes.Match;
import com.matcherjava.extensiontypes.Rule;
import java.io.IOException;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.io.ObjectStreamField;
import java.io.Serializable;
import java.lang.ref.Cleaner;
import java.lang.ref.Reference;
import java.util.Objects;
import java.util.Optional;
import java.util.OptionalLong;
import java.util.concurrent.locks.ReentrantReadWriteLock;
import java.util.function.LongFunction;

/** A native matcher. Positions are half-open UTF-8 byte offsets. */
public final class Matcher implements AutoCloseable, Serializable {
  private static final long serialVersionUID = 1L;
  // Preserve the original stream field without retaining a second rule table.
  private static final ObjectStreamField[] serialPersistentFields = {
      new ObjectStreamField("configBytes", byte[].class)
  };
  private static final Cleaner CLEANER = Cleaner.create();
  private transient long pointer;
  private transient Cleaner.Cleanable cleanable;
  private transient ReentrantReadWriteLock lifecycle;

  /** Constructs a matcher from a serialized rule table. */
  public Matcher(byte[] configBytes) {
    initialize(Objects.requireNonNull(configBytes, "configBytes"));
  }

  private void initialize(byte[] configBytes) {
    lifecycle = new ReentrantReadWriteLock();
    pointer = MatcherJava.create(configBytes);
    if (pointer == 0) {
      throw new IllegalStateException("Failed to initialize Matcher");
    }
    long owned = pointer;
    cleanable = CLEANER.register(this, () -> MatcherJava.destroy(owned));
  }

  static void checkId(long id) {
    if (id < 0 || id > 0xffff_ffffL) {
      throw new IllegalArgumentException("Rule ID must be an unsigned 32-bit integer");
    }
  }

  private long checkedPointer() {
    if (pointer == 0) {
      throw new IllegalStateException("Matcher is closed");
    }
    return pointer;
  }

  private static byte[] bytes(String text) {
    return Utf8.encode(text);
  }

  private static byte[][] bytes(String[] texts) {
    byte[][] result = new byte[texts.length][];
    for (int i = 0; i < texts.length; i++) {
      result[i] = bytes(texts[i]);
    }
    return result;
  }

  private <T> T read(LongFunction<T> action) {
    var lock = lifecycle.readLock();
    lock.lock();
    try {
      return action.apply(checkedPointer());
    } finally {
      lock.unlock();
      Reference.reachabilityFence(this);
    }
  }

  /** Returns whether any rule matches. */
  public boolean isMatch(String text) {
    return read(ptr -> MatcherJava.isMatch(ptr, bytes(text)));
  }

  private long[] query(String text, Operation operation) {
    return read(ptr -> MatcherJava.query(ptr, bytes(text), operation.ordinal()));
  }

  private long[][] batchQuery(String[] texts, Operation operation) {
    byte[][] encoded = bytes(texts);
    byte[] packed = packTexts(encoded);
    return read(ptr -> packed == null
        ? MatcherJava.batchQuery(ptr, encoded, operation.ordinal())
        : MatcherJava.batchQueryPacked(ptr, packed, operation.ordinal()));
  }

  // Keep the additional packed allocation bounded. Larger batches use byte[][].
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
      int length = text.length;
      packed[offset++] = (byte) (length >>> 24);
      packed[offset++] = (byte) (length >>> 16);
      packed[offset++] = (byte) (length >>> 8);
      packed[offset++] = (byte) length;
      System.arraycopy(text, 0, packed, offset, length);
      offset += length;
    }
    return packed;
  }

  /** Returns any matching rule ID. */
  public OptionalLong findAny(String text) {
    long[] result = query(text, Operation.FIND_ANY);
    return result.length == 0 ? OptionalLong.empty() : OptionalLong.of(result[0]);
  }

  /** Returns all matching rule IDs. */
  public long[] matchIds(String text) {
    return query(text, Operation.MATCH_IDS);
  }

  /** Returns the earliest proof. */
  public Optional<Match> find(String text) {
    long[] result = query(text, Operation.FIND);
    return result.length == 0 ? Optional.empty() : Optional.of(matchAt(result, 0));
  }

  /** Returns one earliest proof per matching rule, in unspecified order. */
  public Match[] findAll(String text) {
    return matches(query(text, Operation.FIND_ALL));
  }

  /** Looks up the original rule and its transform. */
  public Optional<Rule> rule(long id) {
    checkId(id);
    return read(ptr -> Optional.ofNullable(MatcherJava.rule(ptr, id)));
  }

  /** Checks each input for a match. */
  public boolean[] batchIsMatch(String[] texts) {
    byte[][] encoded = bytes(texts);
    byte[] packed = packTexts(encoded);
    return read(ptr -> packed == null
        ? MatcherJava.batchIsMatch(ptr, encoded)
        : MatcherJava.batchIsMatchPacked(ptr, packed));
  }

  /** Returns -1 for each text with no matching rule. */
  public long[] batchFindAny(String[] texts) {
    byte[][] encoded = bytes(texts);
    byte[] packed = packTexts(encoded);
    return read(ptr -> packed == null
        ? MatcherJava.batchFindAny(ptr, encoded)
        : MatcherJava.batchFindAnyPacked(ptr, packed));
  }

  /** Returns matching IDs for each input. */
  public long[][] batchMatchIds(String[] texts) {
    return batchQuery(texts, Operation.MATCH_IDS);
  }

  /** Returns the earliest proof for each input, or null. */
  public Match[] batchFind(String[] texts) {
    long[][] rows = batchQuery(texts, Operation.FIND);
    Match[] result = new Match[rows.length];
    for (int i = 0; i < rows.length; i++) {
      if (rows[i].length != 0) {
        result[i] = matchAt(rows[i], 0);
      }
    }
    return result;
  }

  /** Returns all proofs for each input. */
  public Match[][] batchFindAll(String[] texts) {
    long[][] rows = batchQuery(texts, Operation.FIND_ALL);
    Match[][] result = new Match[rows.length][];
    for (int i = 0; i < rows.length; i++) {
      result[i] = matches(rows[i]);
    }
    return result;
  }

  private static Match matchAt(long[] values, int i) {
    return new Match(values[i], values[i + 1], values[i + 2]);
  }

  private static Match[] matches(long[] values) {
    Match[] result = new Match[values.length / 3];
    for (int i = 0; i < result.length; i++) {
      result[i] = matchAt(values, i * 3);
    }
    return result;
  }

  @Override
  public void close() {
    var lock = lifecycle.writeLock();
    lock.lock();
    try {
      if (pointer != 0) {
        cleanable.clean();
        pointer = 0;
      }
    } finally {
      lock.unlock();
    }
  }

  private void writeObject(ObjectOutputStream out) throws IOException {
    byte[] table;
    try {
      table = read(MatcherJava::serialize);
    } catch (IllegalStateException e) {
      throw new java.io.NotSerializableException("Matcher is closed");
    }
    var fields = out.putFields();
    fields.put("configBytes", table);
    out.writeFields();
  }

  private void readObject(ObjectInputStream in) throws IOException, ClassNotFoundException {
    var table = (byte[]) in.readFields().get("configBytes", null);
    if (table == null) {
      throw new java.io.InvalidObjectException("Missing matcher configuration");
    }
    initialize(table);
  }
}
