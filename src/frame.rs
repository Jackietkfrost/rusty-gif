use image::RgbImage;

#[derive(Clone, Debug)]
pub struct Frame {
    pub id: u64,
    pub image: RgbImage,
    pub delay_cs: u16,
}

impl Frame {
    pub fn new(id: u64, image: RgbImage, delay_cs: u16) -> Self {
        Self {
            id,
            image,
            delay_cs: delay_cs.max(2),
        }
    }
}
