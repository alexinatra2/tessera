#[must_use]
pub const fn usize_to_u32(value: usize) -> u32 {
    let bytes = value.to_le_bytes();
    #[cfg(target_pointer_width = "64")]
    {
        let [b0, b1, b2, b3, _, _, _, _] = bytes;
        u32::from_le_bytes([b0, b1, b2, b3])
    }
    #[cfg(target_pointer_width = "32")]
    {
        u32::from_le_bytes(bytes)
    }
}
