/*
* encoder.rs
*
* The point of this file:
* encode the wasm binaries using brotli and base64
* return a Base, which means what goes into a <pre> tag inside the html
*
* base64 is highly optimized for encode/decode
* we will eventually implement base94 if there is a need
*
* so what do we need to do to encode
* we read the file from a filepath
*
* we compress with brotli (or not)
*
* we encode as base64
*
* we return the id and the utf-8 compatible string
*/

// external
use base64::prelude::*;
use sha2::{Sha256, Digest};
// local
use crate::error::{HistosResult, EncodeError};

/// base64 crate's implementation of byte array base64 encoding.
///
/// could be optimized to SIMD later
///
/// # Errors
///
/// This function is infallible.
///
/// # Examples
///
/// ```
/// # use histos::encoder::base64_encode;
/// let encoded = base64_encode(b"hello world");
/// ```
pub fn base64_encode(buffer: &[u8]) -> String {
    BASE64_STANDARD.encode(&buffer)
}

/// Encodes a byte array into brotli compression format
///
/// We use harcoded quality 9 and window size 22. Found that it was the optimal compression size.
///
/// # Errors
///
/// - Returns [`EncodeError::Brotli`] if the brotli compressor returns an I/O error.
///
/// # Examples
///
/// ```
/// # use histos::encoder::brotli_encode;
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let compressed = brotli_encode(b"hello world")?;
/// # Ok(())
/// # }
/// ```
pub fn brotli_encode(
    buffer: &[u8]
) -> HistosResult<Vec<u8>> {
    let mut compressed_buffer = Vec::new();
    println!("brotli compression");
    brotli::BrotliCompress(
        &mut &buffer[..],           // input buffer as a Read impl
        &mut compressed_buffer,     // output buffer as a Write impl
        &brotli::enc::BrotliEncoderParams {
            //quality: 11,          // quality (0-11)
            quality: 9,             // try 9 as sweet spot
            lgwin: 22,              // Window size (recommended 20-22)
            ..Default::default()
        }
    ).map_err(EncodeError::Brotli)?;
    println!("brotli done");
    Ok(compressed_buffer)
}

/// Generates a Sha256 hash for IndexDB runtime system.
///
/// We use this hash to compare it to the as the key in the hashtable. If the hash is the same you
/// can use the already stored decompressed and decoded binary. Speeding consecutive load times up
/// while making sure new binaries get loaded on new deployments. 
/// 
/// # Errors
///
/// This function is infallible.
///
/// # Examples
///
/// ```
/// # use histos::encoder::hash_encode;
/// let hex = hash_encode(b"hello");
/// ```
pub fn hash_encode(buffer: &[u8]) -> String {
    let hash = Sha256::digest(&buffer);
    assert_eq!(hash.len(), 32);
    //format!("{:x}", hash) no longer works so we replace it
    // arithmetic: the hex code is computed via math because we can get LLVM to
    // vectorize this always 32 byte write instead of scalar cause its good 
    // to look for places to do this... computer programming!
    // we could do the same with replacing sha256 lib and making our own hash
    // checked vs NEON SIMD for ARM and x86_64
    let mut hex = [0u8; 64];
    for i in 0..32 {
        // right shift the high nibble
        let hi = hash[i] >> 4;
        // bitwise and mask on the low nibble with 00001111
        let lo = hash[i] & 0x0F;
        // turn into ascii character code via byte literal arithmetic
        hex[2 * i] = hi + if hi < 10 { b'0' } else { b'a' - 10 };
        hex[2 * i + 1] = lo + if lo < 10 { b'0' } else { b'a' - 10};
    }
    String::from_utf8(hex.to_vec()).expect("hex digits should be ASCII")
}
