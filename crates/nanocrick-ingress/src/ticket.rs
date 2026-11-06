//! The coat-check ticket (`ingress-design.md` §5).
use bytemuck::{Pod, Zeroable};
use nc_abi::WireRecord;

/// The 16-byte claim ticket in `payload[0..16]`: where a record's blob lies in `slab.bin`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct CoatTicket {
    /// Payload bytes 0..8: the blob's byte offset in the slab.
    pub slab_offset: u64,
    /// Payload bytes 8..12: the blob's length.
    pub slab_len: u32,
    /// Payload bytes 12..16: CRC-32/ISO-HDLC of the blob.
    pub slab_crc32: u32,
}

const _: () = assert!(std::mem::size_of::<CoatTicket>() == 16);

impl CoatTicket {
    /// The ticket in `rec.payload[0..16]`, little-endian.
    // @spec NC-INGRESS-COAT-006
    pub fn read(rec: &WireRecord) -> CoatTicket {
        CoatTicket { slab_offset: rec.payload_u64(0), slab_len: rec.payload_u32(8), slab_crc32: rec.payload_u32(12) }
    }
    /// Writes the ticket into `rec.payload[0..16]`, little-endian.
    // @spec NC-INGRESS-COAT-006
    pub fn write(&self, rec: &mut WireRecord) {
        rec.set_payload_u64(0, self.slab_offset);
        rec.set_payload_u32(8, self.slab_len);
        rec.set_payload_u32(12, self.slab_crc32);
    }
}
