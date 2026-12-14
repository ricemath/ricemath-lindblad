//! The lane kernel of the batch functions: the scalar kernel, in chunks of at most 64 lanes.

/// The most lanes in one chunk.
pub(crate) const CHUNK: usize = 64;

/// Names the kernel that runs the batch functions.
///
/// # Usage
///
/// Call it to see which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_lindblad::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`bloch_state_batch`](super::bloch_state_batch)
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Runs `lane` for each lane in order, one chunk of at most 64 lanes at a time.
/// Each lane does the operations of the scalar function, in the same order.
/// It returns the first lane that failed, with its error. A failed lane writes nothing.
pub(crate) fn run<E, I, F>(lanes: I, mut lane: F) -> Option<(usize, E)>
where
    I: Iterator,
    F: FnMut(I::Item) -> Result<(), E>,
{
    let mut first = None;
    let mut lanes = lanes.enumerate().peekable();
    while lanes.peek().is_some() {
        for (i, item) in lanes.by_ref().take(CHUNK) {
            if let Err(e) = lane(item) {
                first.get_or_insert((i, e));
            }
        }
    }
    first
}
