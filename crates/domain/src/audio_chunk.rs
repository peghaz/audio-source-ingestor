use bytes::Bytes;

#[derive(Debug, Clone)]
pub struct EncodedPacket {
    pub payload: Bytes,
    pub pts_ms: Option<u64>,
    pub end_of_stream: bool,
}

#[derive(Debug, Clone)]
pub struct PCMFrameBatch {
    pub samples: Bytes,
    pub sample_rate: u32,
    pub channels: u16,
    pub sample_format: String,
    pub frame_count: usize,
    pub start_time_ms: u64,
    pub end_time_ms: u64,
}

#[derive(Debug, Clone)]
pub struct AudioChunk {
    pub chunk_id: String,
    pub samples: Bytes,
    pub sample_rate: u32,
    pub channels: u16,
    pub sample_format: String,
    pub start_time_ms: u64,
    pub end_time_ms: u64,
    pub sequence_no: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoded_packet_construction() {
        let pkt = EncodedPacket {
            payload: Bytes::from_static(b"aac-data"),
            pts_ms: Some(1000),
            end_of_stream: false,
        };
        assert_eq!(pkt.payload.len(), 8);
        assert_eq!(pkt.pts_ms, Some(1000));
        assert!(!pkt.end_of_stream);
    }

    #[test]
    fn encoded_packet_end_of_stream() {
        let pkt = EncodedPacket {
            payload: Bytes::new(),
            pts_ms: None,
            end_of_stream: true,
        };
        assert!(pkt.end_of_stream);
        assert!(pkt.payload.is_empty());
    }

    #[test]
    fn pcm_frame_batch_construction() {
        let samples = Bytes::from(vec![0u8; 3200]);
        let batch = PCMFrameBatch {
            samples: samples.clone(),
            sample_rate: 16_000,
            channels: 1,
            sample_format: "s16le".into(),
            frame_count: 1600,
            start_time_ms: 0,
            end_time_ms: 100,
        };
        assert_eq!(batch.samples.len(), 3200);
        assert_eq!(batch.sample_rate, 16_000);
        assert_eq!(batch.channels, 1);
        assert_eq!(batch.frame_count, 1600);
    }

    #[test]
    fn audio_chunk_construction() {
        let chunk = AudioChunk {
            chunk_id: "chunk-0".into(),
            samples: Bytes::from(vec![0u8; 160_000]),
            sample_rate: 16_000,
            channels: 1,
            sample_format: "s16le".into(),
            start_time_ms: 0,
            end_time_ms: 5000,
            sequence_no: 0,
        };
        assert_eq!(chunk.chunk_id, "chunk-0");
        assert_eq!(chunk.samples.len(), 160_000);
        assert_eq!(chunk.sequence_no, 0);
        assert_eq!(chunk.end_time_ms - chunk.start_time_ms, 5000);
    }

    #[test]
    fn clone_preserves_data() {
        let chunk = AudioChunk {
            chunk_id: "chunk-1".into(),
            samples: Bytes::from_static(b"pcm"),
            sample_rate: 44_100,
            channels: 2,
            sample_format: "f32le".into(),
            start_time_ms: 100,
            end_time_ms: 200,
            sequence_no: 1,
        };
        let cloned = chunk.clone();
        assert_eq!(cloned.chunk_id, "chunk-1");
        assert_eq!(cloned.samples, chunk.samples);
        assert_eq!(cloned.sequence_no, 1);
    }
}
