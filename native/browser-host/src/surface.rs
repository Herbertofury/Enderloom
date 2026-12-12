//! The producer's retained host-surface v1 example only. No generic decoder,
//! browser subprocess, profile, page input or authority over host actions.
use crate::{Side, Split, DIVIDER};
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path, sync::Arc};

const W: usize = 960;
const H: usize = 640;
const STRIDE: usize = W * 4;
const HEADER: usize = 624;
pub const FRAME_BYTES: usize = HEADER + STRIDE * H;
pub const FRAME_SHA256: &str = "708add5eb51aabcf82099efc104796fc8c80128600af2b498cc24d0d6a77b663";

#[derive(Debug, PartialEq, Eq)]
pub enum SurfaceError {
    Read,
    Size,
    UnreviewedFrame,
    Stale,
    Viewport,
}

pub struct Capture(Box<[u8]>);

impl Capture {
    /// A bounded, finite offline capture only. The checksum covers the exact v1
    /// header (including authorizes_host_action:false), LF and all RGBA rows.
    pub fn open(path: &Path) -> Result<Self, SurfaceError> {
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err(SurfaceError::Read);
        }
        let input = File::open(path).map_err(|_| SurfaceError::Read)?;
        if !input
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() == FRAME_BYTES as u64)
        {
            return Err(SurfaceError::Size);
        }
        let mut bytes = Vec::with_capacity(FRAME_BYTES + 1);
        input
            .take((FRAME_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| SurfaceError::Read)?;
        if bytes.len() != FRAME_BYTES {
            return Err(SurfaceError::Size);
        }
        if format!("{:x}", Sha256::digest(&bytes)) != FRAME_SHA256 {
            return Err(SurfaceError::UnreviewedFrame);
        }
        Ok(Self(bytes.into_boxed_slice()))
    }
}

/// The wire's P1 label is shared by independent producers. A ticket is bound
/// to a particular host layout instead and is consumed on use.
pub struct Ticket(Arc<()>);

impl Split {
    pub fn invalidate_surface(&mut self) {
        // Ordinary drags without an in-flight paint need no allocation.
        if Arc::strong_count(&self.epoch) > 1 {
            self.epoch = Arc::new(());
        }
    }

    pub fn ticket(&self, height: u32) -> Result<Ticket, SurfaceError> {
        let width = match self.browser {
            Side::Left => self.left,
            Side::Right => self.available - self.left,
        };
        if width as usize != W || height as usize != H {
            return Err(SurfaceError::Viewport);
        }
        Ok(Ticket(Arc::clone(&self.epoch)))
    }

    /// Copy only the page slot in a top-down premultiplied RGBA host canvas.
    /// Leave the divider, host controls and other workspace byte-identical.
    pub fn paint(
        &self,
        ticket: Ticket,
        capture: &Capture,
        canvas: &mut [u8],
    ) -> Result<(), SurfaceError> {
        if !Arc::ptr_eq(&ticket.0, &self.epoch) {
            return Err(SurfaceError::Stale);
        }
        let stride = (self.available + DIVIDER) as usize * 4;
        if canvas.len() != stride * H {
            return Err(SurfaceError::Viewport);
        }
        let start = if self.browser == Side::Left {
            0
        } else {
            (self.left + DIVIDER) as usize * 4
        };
        for (dst, src) in canvas
            .chunks_exact_mut(stride)
            .zip(capture.0[HEADER..].as_chunks::<STRIDE>().0)
        {
            dst[start..start + STRIDE].copy_from_slice(src);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_p1_labels_are_not_interchangeable_and_relayout_invalidates_old_tickets() {
        let mut pane = Split::new(1438, 460. / 1420., Side::Right).unwrap();
        let other = Split::new(1438, 460. / 1420., Side::Right).unwrap();
        // Supplied only to detect an attempted write on refusal, not as an admitted frame.
        let sentinel = Capture(Box::default());
        let mut canvas = [1, 2, 3, 4];
        let ticket = pane.ticket(640).unwrap();
        assert_eq!(
            other.paint(ticket, &sentinel, &mut canvas),
            Err(SurfaceError::Stale)
        );
        let stale = pane.ticket(640).unwrap();
        pane.begin(9, 900, crate::Focus::Divider);
        pane.moved(9, 930);
        pane.preview();
        assert!(matches!(pane.ticket(640), Err(SurfaceError::Viewport)));
        pane.cancel(9);
        assert_eq!(
            pane.paint(stale, &sentinel, &mut canvas),
            Err(SurfaceError::Stale)
        );
        let detached = pane.ticket(640).unwrap();
        pane.invalidate_surface();
        assert_eq!(
            pane.paint(detached, &sentinel, &mut canvas),
            Err(SurfaceError::Stale)
        );
        assert_eq!(
            pane.paint(pane.ticket(640).unwrap(), &sentinel, &mut canvas),
            Err(SurfaceError::Viewport)
        );
        assert_eq!(canvas, [1, 2, 3, 4]);
    }
}
