//! What can go wrong in the GPU layer.

use std::error::Error;
use std::fmt;

/// The cause of an error, kept for `source()`.
pub(crate) type Cause = Box<dyn Error + Send + Sync>;

/// Why the canvas gave no frame to draw into this time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoFrameReason {
    /// The frame did not arrive in time.
    Timeout,
    /// The canvas is not visible.
    Occluded,
    /// The surface changed; it was set up again.
    Outdated,
    /// The surface was lost.
    Lost,
    /// A validation error; the uncaptured-error handler logged it in full.
    Validation,
}

impl fmt::Display for NoFrameReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let word = match self {
            Self::Timeout => "timed out",
            Self::Occluded => "occluded",
            Self::Outdated => "outdated",
            Self::Lost => "lost",
            Self::Validation => "validation error",
        };
        f.write_str(word)
    }
}

/// What can go wrong in the GPU layer. `Display` gives Defiant's own sentence;
/// `source()` gives the cause.
#[derive(Debug)]
pub enum GpuError {
    /// The canvas would not give the GPU a surface.
    Surface(Cause),
    /// No GPU to use (in the browser: no WebGPU).
    Adapter(Cause),
    /// The GPU would not open.
    Device(Cause),
    /// The surface offers no format.
    NoFormat,
    /// The surface offers no alpha mode.
    NoAlphaMode,
    /// The canvas gave no frame to draw into this time.
    NoFrame(NoFrameReason),
    /// A headless core wider or taller than the GPU's largest texture.
    TargetTooLarge {
        /// The width asked for.
        width: u32,
        /// The height asked for.
        height: u32,
        /// The largest side the GPU allows.
        limit: u32,
    },
    /// The pixels did not come back.
    Readback(Cause),
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surface(_) => f.write_str("the canvas would not give the GPU a surface"),
            Self::Adapter(_) => f.write_str("no GPU to use (in the browser: no WebGPU)"),
            Self::Device(_) => f.write_str("the GPU would not open"),
            Self::NoFormat => f.write_str("the surface offers no pixel format"),
            Self::NoAlphaMode => f.write_str("the surface offers no alpha mode"),
            Self::NoFrame(reason) => write!(f, "the canvas gave no frame to draw into: {reason}"),
            Self::TargetTooLarge {
                width,
                height,
                limit,
            } => write!(
                f,
                "a headless target of {width}x{height} is larger than the GPU allows ({limit})"
            ),
            Self::Readback(_) => f.write_str("the pixels did not come back from the GPU"),
        }
    }
}

impl Error for GpuError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Surface(cause)
            | Self::Adapter(cause)
            | Self::Device(cause)
            | Self::Readback(cause) => Some(cause.as_ref()),
            Self::NoFormat | Self::NoAlphaMode | Self::NoFrame(_) | Self::TargetTooLarge { .. } => {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{GpuError, NoFrameReason};

    #[test]
    fn a_failure_found_by_defiant_has_no_cause() {
        assert!(GpuError::NoFormat.source().is_none());
        assert_eq!(
            GpuError::NoFormat.to_string(),
            "the surface offers no pixel format"
        );
    }

    #[test]
    fn a_cause_is_kept_for_source() {
        let error = GpuError::Readback("map failed".into());
        assert_eq!(
            error.source().map(ToString::to_string).as_deref(),
            Some("map failed")
        );
    }

    #[test]
    fn a_missing_frame_names_why() {
        let text = GpuError::NoFrame(NoFrameReason::Occluded).to_string();
        assert!(text.contains("occluded"), "{text}");
    }
}
