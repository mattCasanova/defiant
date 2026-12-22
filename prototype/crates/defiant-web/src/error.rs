//! What can go wrong in the web host.

use std::error::Error;
use std::fmt;

use defiant_gpu::GpuError;

/// What can go wrong starting Defiant on a page.
#[derive(Debug)]
pub enum WebError {
    /// The page has no `window` (a worker, say).
    NoWindow,
    /// The page has no `document`.
    NoDocument,
    /// No element with that id.
    NoCanvas {
        /// The id looked for.
        id: String,
    },
    /// The element with that id is not a `<canvas>`.
    NotACanvas {
        /// The id looked for.
        id: String,
    },
    /// Setting up or using the GPU failed.
    Gpu(GpuError),
}

impl fmt::Display for WebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWindow => f.write_str("the page has no window"),
            Self::NoDocument => f.write_str("the page has no document"),
            Self::NoCanvas { id } => write!(f, "no element with id \"{id}\" on the page"),
            Self::NotACanvas { id } => {
                write!(f, "the element with id \"{id}\" is not a <canvas>")
            }
            Self::Gpu(error) => write!(f, "the GPU failed: {error}"),
        }
    }
}

impl Error for WebError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Gpu(error) => Some(error),
            Self::NoWindow | Self::NoDocument | Self::NoCanvas { .. } | Self::NotACanvas { .. } => {
                None
            }
        }
    }
}

impl From<GpuError> for WebError {
    fn from(error: GpuError) -> Self {
        Self::Gpu(error)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use defiant_gpu::GpuError;

    use super::WebError;

    #[test]
    fn each_error_names_its_canvas() {
        let missing = WebError::NoCanvas {
            id: "defiant".to_owned(),
        };
        let wrong = WebError::NotACanvas {
            id: "other".to_owned(),
        };
        assert!(missing.to_string().contains("\"defiant\""), "{missing}");
        assert!(wrong.to_string().contains("\"other\""), "{wrong}");
    }

    #[test]
    fn a_gpu_failure_keeps_the_gpu_error_as_its_cause() {
        let error = WebError::from(GpuError::NoFormat);
        assert_eq!(
            error.source().map(ToString::to_string).as_deref(),
            Some("the surface offers no pixel format")
        );
    }
}
