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
        System.out.println("Java binding contract passed");
    }
}
