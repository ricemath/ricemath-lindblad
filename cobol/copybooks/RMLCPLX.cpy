      * RmLindbladComplex (double): one entry is 16 bytes. Matrices are
      * stored by rows, as in the C library. Use OCCURS for a matrix.
       01 RM-LINDBLAD-COMPLEX.
          05 RM-RE                     USAGE COMP-2.
          05 RM-IM                     USAGE COMP-2.
      * RmLindbladComplex_f32 (float): one entry is 8 bytes.
       01 RM-LINDBLAD-COMPLEX-F32.
          05 RM-RE-F32                 USAGE COMP-1.
          05 RM-IM-F32                 USAGE COMP-1.
