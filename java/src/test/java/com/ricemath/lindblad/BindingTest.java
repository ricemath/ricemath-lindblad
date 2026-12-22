package com.ricemath.lindblad;

/** Runs the public binding contract without a test dependency. */
public final class BindingTest {
    private BindingTest() {}

    /** Run all checks.
     * @param args unused
     */
    public static void main(String[] args) {
        double[] out = new double[8];
        Lindblad.destroy(2, out);
        if (Math.abs(out[2] - 1) > 1e-15) throw new AssertionError("destroy");
        try {
            Lindblad.destroy(0, out);
            throw new AssertionError("invalid dimension accepted");
        } catch (LindbladException error) {
            if (error.kind() != LindbladException.Kind.INVALID_INPUT
                    || !error.field().equals("d") || error.reason().isEmpty()) {
                throw new AssertionError(error);
            }
        }
        double[] before = out.clone();
        try {
            Lindblad.destroy(2, new double[0]);
            throw new AssertionError("short buffer accepted");
        } catch (LindbladException error) {
            var detail = error.detail();
            if (!error.field().equals("out") || detail.set() != 0
                    || detail.expected() != 0 || detail.found() != 0 || detail.index() != 0
                    || Double.doubleToRawLongBits(detail.expectedValue()) != 0
                    || Double.doubleToRawLongBits(detail.foundValue()) != 0) throw new AssertionError(detail);
        }
        try {
            Lindblad.thermalState(2, -1.0, out);
            throw new AssertionError("negative occupation accepted");
        } catch (LindbladException error) {
            if (!java.util.Arrays.equals(before, out)) throw new AssertionError("failed call wrote output");
            if (!error.field().equals("nbar")) throw new AssertionError(error);
        }
        try {
            Lindblad.destroy(2, new double[3]);
            throw new AssertionError("odd complex array accepted");
        } catch (IllegalArgumentException expected) {
            if (!expected.getMessage().contains("odd complex")) throw new AssertionError(expected);
        }
        if (Lindblad.errorKind(257) != LindbladException.Kind.INVALID_INPUT
                || !Lindblad.errorKindName(257).equals("invalid_input")
                || Lindblad.version().isBlank()) throw new AssertionError("fixed utilities");
        float[] small = new float[8];
        Lindblad.destroy(2, small);
        if (Float.floatToIntBits(small[2]) != Float.floatToIntBits(1)) throw new AssertionError("float output");
        System.out.println("Java binding contract passed");
    }
}
