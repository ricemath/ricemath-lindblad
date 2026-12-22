package com.ricemath.lindblad;

/** Native failure with the complete caller-owned C error detail. */
public final class LindbladException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Native error categories. */
    public enum Kind {
        /** Successful status (used only by the decoder). */
        OK,
        /** Invalid argument. */
        INVALID_INPUT,
        /** No numerical result exists. */
        NO_VALUE,
        /** A required pointer is null. */
        NULL_POINTER,
        /** A native panic was caught. */
        PANIC,
        /** An unrecognized native failure. */
        UNKNOWN_ERROR;

        static Kind fromCode(int code) {
            return code >= 0 && code < values().length ? values()[code] : UNKNOWN_ERROR;
        }
    }

    /** All numeric values and presence flags from the C detail.
     * Unsigned 64-bit values retain their bits in Java long values.
     * Flags 1, 2, 4, 8 and 16 indicate expected, found, index, expectedValue
     * and foundValue respectively.
     * @param code encoded native failure
     * @param set numeric presence flags
     * @param expected expected count
     * @param found actual count
     * @param index failing entry
     * @param expectedValue expected numeric value
     * @param foundValue actual numeric value
     * @param field argument or core field
     * @param reason native explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
                         double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}

    /** Complete serialized native failure detail. */
    private final Detail detail;

    LindbladException(Detail detail) {
        super(Kind.fromCode(detail.code() & 255) + ": " + detail.field() + ": " + detail.reason());
        this.detail = detail;
    }

    /** Get the category.
     * @return error kind
     */
    public Kind kind() { return Kind.fromCode(detail.code() & 255); }

    /** Get the detailed native error.
     * @return all native fields
     */
    public Detail detail() { return detail; }

    /** Get the argument name.
     * @return native field name
     */
    public String field() { return detail.field(); }

    /** Get the explanation.
     * @return native explanation
     */
    public String reason() { return detail.reason(); }
}
