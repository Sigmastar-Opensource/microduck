//! Frame-preserving little-endian PCM decoding; no resampling or channel averaging.
use anyhow::{Result, ensure};

pub struct Pcm16 {
    channels: usize,
    channel: usize,
    pending: Vec<u8>,
}
impl Pcm16 {
    pub fn new(channels: usize, channel: usize) -> Result<Self> {
        ensure!(
            channels > 0 && channels <= 64 && channel < channels,
            "invalid PCM channel selection"
        );
        Ok(Self {
            channels,
            channel,
            pending: Vec::new(),
        })
    }
    /// A pipe read may split a sample or stereo frame. Retain that tail until the next read.
    pub fn decode(&mut self, bytes: &[u8], out: &mut Vec<f32>) {
        self.pending.extend_from_slice(bytes);
        let stride = self.channels * 2;
        let count = self.pending.len() / stride * stride;
        out.clear();
        out.extend(self.pending[..count].chunks_exact(stride).map(|frame| {
            let offset = self.channel * 2;
            i16::from_le_bytes([frame[offset], frame[offset + 1]]) as f32 / 32768.0
        }));
        self.pending.drain(..count);
    }
    pub fn finish(&self) -> Result<()> {
        ensure!(
            self.pending.is_empty(),
            "truncated PCM frame at end of stream"
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn right_channel_survives_arbitrary_pipe_reads() {
        let bytes = [123i16, -32768, 222, 16384]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>();
        let mut pcm = Pcm16::new(2, 1).unwrap();
        let mut out = Vec::new();
        let mut all = Vec::new();
        for b in bytes.chunks(3) {
            pcm.decode(b, &mut out);
            all.extend_from_slice(&out);
        }
        pcm.finish().unwrap();
        assert_eq!(all, [-1.0, 0.5]);
        pcm.decode(&[0], &mut out);
        assert!(pcm.finish().is_err());
    }
}
