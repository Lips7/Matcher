package com.matcherjava;

import com.matcherjava.MatcherJava.Operation;
import com.matcherjava.extensiontypes.Match;
import com.matcherjava.extensiontypes.Rule;
import java.io.IOException;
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
  private static final Cleaner CLEANER = Cleaner.create();
  private transient long pointer;
  private final transient Cleaner.Cleanable cleanable;
  private final transient ReentrantReadWriteLock lifecycle = new ReentrantReadWriteLock();

  /** Constructs a matcher from a UTF-8 JSON rule list. */
  public Matcher(byte[] configBytes) {
    this(MatcherJava.create(Objects.requireNonNull(configBytes, "configBytes")));
  }

  Matcher(long nativePointer) {
    pointer = nativePointer;
    if (pointer == 0) {
      throw new IllegalStateException("Failed to initialize Matcher");
    }
    cleanable = CLEANER.register(this, () -> MatcherJava.destroy(nativePointer));
  }

  private long checkedPointer() {
    if (pointer == 0) {
      throw new IllegalStateException("Matcher is closed");
    }
    return pointer;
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
    return read(ptr -> MatcherJava.isMatch(ptr, Codec.encode(text)));
  }

  private long[] query(String text, Operation operation) {
    return read(ptr -> MatcherJava.query(ptr, Codec.encode(text), operation.value));
  }

  @FunctionalInterface
  private interface BatchQuery<I, T> {
    T run(long pointer, I input);
  }

  private <T> T batch(String[] texts, BatchQuery<byte[][], T> rows, BatchQuery<byte[], T> packed) {
    byte[][] encoded = Codec.bytes(texts);
    byte[] buffer = Codec.packTexts(encoded);
    return read(ptr -> buffer == null ? rows.run(ptr, encoded) : packed.run(ptr, buffer));
  }

  private long[][] batchQuery(String[] texts, Operation operation) {
    return batch(texts,
        (ptr, rows) -> MatcherJava.batchQuery(ptr, rows, operation.value),
        (ptr, buffer) -> MatcherJava.batchQueryPacked(ptr, buffer, operation.value));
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
    return result.length == 0 ? Optional.empty() : Optional.of(Codec.matchAt(result, 0));
  }

  /** Returns one earliest proof per matching rule, in unspecified order. */
  public Match[] findAll(String text) {
    return Codec.matches(query(text, Operation.FIND_ALL));
  }

  /** Looks up the original rule and its transform. */
  public Optional<Rule> rule(long id) {
    Codec.checkId(id);
    return read(ptr -> Optional.ofNullable(MatcherJava.rule(ptr, id)));
  }

  /** Checks each input for a match. */
  public boolean[] batchIsMatch(String[] texts) {
    return batch(texts, MatcherJava::batchIsMatch, MatcherJava::batchIsMatchPacked);
  }

  /** Returns -1 for each text with no matching rule. */
  public long[] batchFindAny(String[] texts) {
    return batch(texts, MatcherJava::batchFindAny, MatcherJava::batchFindAnyPacked);
  }

  /** Returns matching IDs for each input. */
  public long[][] batchMatchIds(String[] texts) {
    return batchQuery(texts, Operation.MATCH_IDS);
  }

  /** Returns the earliest proof for each input, or null. */
  public Match[] batchFind(String[] texts) {
    return Codec.firstMatches(batchQuery(texts, Operation.FIND));
  }

  /** Returns one earliest proof per matching rule for each input, in unspecified rule order. */
  public Match[][] batchFindAll(String[] texts) {
    return Codec.allMatches(batchQuery(texts, Operation.FIND_ALL));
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

  private Object writeReplace() throws java.io.ObjectStreamException {
    try {
      return read(ptr -> new Serialized(MatcherJava.serialize(ptr)));
    } catch (IllegalStateException e) {
      throw new java.io.NotSerializableException("Matcher is closed");
    }
  }

  private void readObject(java.io.ObjectInputStream in) throws IOException {
    throw new java.io.InvalidObjectException("Serialization proxy required");
  }

  private record Serialized(byte[] table) implements Serializable {
    private Object readResolve() {
      return new Matcher(table);
    }
  }
}
