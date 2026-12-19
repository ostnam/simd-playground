//! Basically an implementation of https://arxiv.org/abs/1910.05109v1
use std::arch::x86_64::{
    _mm512_loadu_si512, _mm512_multishift_epi64_epi8, _mm512_permutexvar_epi8, _mm512_storeu_si512,
};
use std::simd::Simd;

const B64_TABLE: [u8; 64] = [
    b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K', b'L', b'M', b'N', b'O', b'P',
    b'Q', b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'a', b'b', b'c', b'd', b'e', b'f',
    b'g', b'h', b'i', b'j', b'k', b'l', b'm', b'n', b'o', b'p', b'q', b'r', b's', b't', b'u', b'v',
    b'w', b'x', b'y', b'z', b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'+', b'/',
];

/// Represents the error caused by incorrect buffer size for encoding/decoding base64.
#[derive(Debug)]
pub struct BufSizeError;

pub fn encode_avx512(in_buf: &[u8], out_buf: &mut [u8]) -> Result<(), BufSizeError> {
    if encoded_len(in_buf) != out_buf.len() {
        return Err(BufSizeError);
    }
    unsafe {
        // Safety: TODO
        for (in_chunk, out_chunk) in in_buf.chunks(48).zip(out_buf.chunks_mut(64)) {
            let reg = _mm512_loadu_si512(in_chunk.as_ptr().cast());

            // first we need to move bytes around in reg to set them up for the vpmultishiftqb
            // at the end, every 4-byte chunk has the content from the matching 3 bytes of input
            let reg = _mm512_permutexvar_epi8(
                Simd::from_array([
                    1_u8, 0, 2, 1, 4, 3, 5, 4, 7, 6, 8, 7, 10, 9, 11, 10, 13, 12, 14, 13, 16, 15,
                    17, 16, 19, 18, 20, 19, 22, 21, 23, 22, 25, 24, 26, 25, 28, 27, 29, 28, 31, 30,
                    32, 31, 34, 33, 35, 34, 37, 36, 38, 37, 40, 39, 41, 40, 43, 42, 44, 43, 46, 45,
                    47, 46,
                ])
                .into(),
                reg.into(),
            );

            // now we do a bit shift on 4-bytes chunks, so that the lower 6 bits are the right ones
            let reg = _mm512_multishift_epi64_epi8(
                Simd::from_array({
                    let mut res = [0_u8; 64];
                    for i in 0..8 {
                        res[i * 8..i * 8 + 8].copy_from_slice(&[10, 4, 22, 16, 42, 36, 54, 48]);
                    }
                    res
                })
                .into(),
                reg.into(),
            );

            // then map values via the table
            let reg = _mm512_permutexvar_epi8(reg, Simd::from_array(B64_TABLE).into());

            _mm512_storeu_si512(out_chunk.as_mut_ptr().cast(), reg);
        }
    }
    // TODO: scalar operation on partial last chunk
    Ok(())
}

pub fn decode_avx512(in_buf: &[u8], out_buf: &mut [u8]) -> Result<(), BufSizeError> {
    todo!()
}

#[inline(always)]
/// Includes padding with =
pub fn encoded_len(in_buf: &[u8]) -> usize {
    in_buf
        .len()
        .checked_add(2)
        .unwrap()
        .checked_div(3)
        .unwrap()
        .checked_mul(4)
        .unwrap()
}

#[inline(always)]
pub fn decoded_len(in_buf: &[u8]) -> usize {
    let num_pads = in_buf.iter().rev().take_while(|x| **x == b'=').count();
    in_buf
        .len()
        .checked_mul(3)
        .unwrap()
        .checked_div(4)
        .unwrap()
        .checked_sub(num_pads)
        .unwrap()
}

pub fn scalar_encode(in_buf: &[u8], out_buf: &mut [u8]) -> Result<(), BufSizeError> {
    todo!()
}

pub fn scalar_decode(in_buf: &[u8], out_buf: &mut [u8]) -> Result<(), BufSizeError> {
    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_encode_avx512() {
        let mut res = [0; 64];
        encode_avx512(
            br"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuv",
            &mut res,
        )
        .unwrap();
        assert_eq!(
            &res,
            br"QUJDREVGR0hJSktMTU5PUFFSU1RVVldYWVphYmNkZWZnaGlqa2xtbm9wcXJzdHV2"
        )
    }
}
