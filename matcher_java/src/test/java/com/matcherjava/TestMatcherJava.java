package com.matcherjava;

import static org.junit.Assert.*;

import com.matcherjava.extensiontypes.ProcessType;
import org.junit.Test;

public class TestMatcherJava {

  @Test
  public void testProcessTypeCombine() {
    int combo = ProcessType.combine(ProcessType.DELETE, ProcessType.NORMALIZE);
    assertEquals(ProcessType.DELETE_NORMALIZE.getValue(), combo);
  }

  @Test
  public void testProcessTypeOr() {
    int result = ProcessType.or(ProcessType.DELETE, ProcessType.NORMALIZE);
    assertEquals(ProcessType.DELETE_NORMALIZE.getValue(), result);
  }

  @Test
  public void testProcessTypeAnd() {
    int result = ProcessType.and(
      ProcessType.DELETE_NORMALIZE,
      ProcessType.DELETE
    );
    assertEquals(ProcessType.DELETE.getValue(), result);
  }
}
