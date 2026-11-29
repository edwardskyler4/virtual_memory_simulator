use crate::address::PAGE_SIZE;

pub struct Frame {
    data: Vec<u8>,
}

impl Frame {
    fn new() -> Self {
        Self {
            data: vec![0; PAGE_SIZE],
        }
    }

    fn read(&self, offset: usize) -> Result<u8, String> {
        self.data
            .get(offset)
            .copied()
            .ok_or_else(|| format!("Invalid frame offset: {offset}"))
    }

    fn write(&mut self, offset: usize, value: u8) -> Result<(), String> {
        let byte = self
            .data
            .get_mut(offset)
            .ok_or_else(|| format!("Invalud frame offset: {offset}"))?;

        *byte = value;
        Ok(())
    }
}

pub struct PhysicalMemory {
    frames: Vec<Option<Frame>>,
}

impl PhysicalMemory {
    pub fn new(frame_count: usize) -> Self {
        let frames = (0..frame_count).map(|_| None).collect();

        Self { frames }
    }

    pub fn allocate_frame(&mut self) -> Result<usize, String> {
        for (frame_number, frame) in self.frames.iter_mut().enumerate() {
            if frame.is_none() {
                *frame = Some(Frame::new());
                return Ok(frame_number);
            }
        }

        Err(String::from("No free physical frames available"))
    }

    pub fn free_frame(&mut self, frame_number: usize) -> Result<(), String> {
        let frame = self
            .frames
            .get_mut(frame_number)
            .ok_or_else(|| format!("Invalid frame number: {frame_number}"))?;

        if frame.is_none() {
            return Err(format!("Frame {frame_number} is already free"));
        }

        *frame = None;

        Ok(())
    }

    pub fn read(&self, frame_number: usize, offset: usize) -> Result<u8, String> {
        let frame = self
            .frames
            .get(frame_number)
            .ok_or_else(|| format!("Invalid frame number: {frame_number}"))?;

        let frame = frame
            .as_ref()
            .ok_or_else(|| format!("Frame {frame_number} is not allocated"))?;

        frame.read(offset)
    }

    pub fn write(&mut self, frame_number: usize, offset: usize, value: u8) -> Result<(), String> {
        let frame = self
            .frames
            .get_mut(frame_number)
            .ok_or_else(|| format!("Invalid frame number: {frame_number}"))?;

        let frame = frame
            .as_mut()
            .ok_or_else(|| format!("Frame {frame_number} is not allocated"))?;

        frame.write(offset, value)
    }
}
