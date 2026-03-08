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

