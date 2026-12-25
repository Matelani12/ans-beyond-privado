// `assets/ans/models.pack` and `assets/ans/models/`: the models', animations' and bundles' JSON,
// each file deflated (`tools/models_pack.py` writes them and says how they are laid out). Loose,
// they are 78 MB, more than Starling's compile server takes in a mod. Only the table stays in
// memory: the 13 MB it lists are read a piece at a time, as a mob or an item first needs its own.

/// Where the pack's table is, as `Source::read` is asked for it.
pub const PATH: &str = "assets/ans/models.pack";

/// Where piece `n` of the pack is.
fn piece(n: usize) -> String {
    format!("assets/ans/models/{n:02}.pack")
}

struct Entry {
    path: String,
    piece: usize,
    at: usize,
    packed: usize,
    size: usize,
}

pub struct Pack {
    /// Sorted by path.
    entries: Vec<Entry>,
}

/// More than any file in the pack: a damaged size doesn't ask for all the memory.
const MAX_FILE: usize = 64 << 20;

impl Pack {
    /// The pack whose table is `data`.
    pub fn new(data: &[u8]) -> Option<Self> {
        let u16_at = |at: usize| Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize);
        let u32_at = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
        if data.get(..8)? != b"ANSP0002" {
            return None;
        }
        let count = u32_at(8)?;
        let mut at = 12;
        let mut entries = Vec::new();
        for _ in 0..count {
            let n = u16_at(at)?;
            let path = std::str::from_utf8(data.get(at + 2..at + 2 + n)?).ok()?.to_string();
            at += 2 + n;
            entries.push(Entry { path, piece: u16_at(at)?, at: u32_at(at + 2)?, packed: u32_at(at + 6)?, size: u32_at(at + 10)? });
            at += 14;
        }
        entries.shrink_to_fit();
        Some(Self { entries })
    }

    /// `path`, whole; `file` reads the pack's pieces.
    pub fn read(&self, path: &str, file: impl Fn(&str) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
        let i = self.entries.binary_search_by(|e| e.path.as_str().cmp(path)).ok()?;
        let e = &self.entries[i];
        if e.size > MAX_FILE {
            return None;
        }
        let piece = file(&piece(e.piece))?;
        inflate(piece.get(e.at..e.at.checked_add(e.packed)?)?, e.size)
    }

    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|e| e.path.as_str())
    }
}

struct Bits<'a> {
    src: &'a [u8],
    at: usize,
    hold: u64,
    n: u32,
}

impl Bits<'_> {
    /// At least 48 bits held; past the end they are zeros, which `used_all` tells.
    #[inline]
    fn fill(&mut self) {
        while self.n <= 48 {
            self.hold |= u64::from(self.src.get(self.at).copied().unwrap_or(0)) << self.n;
            self.at += 1;
            self.n += 8;
        }
    }
    /// `n` bits (at most 16) of those held.
    #[inline]
    fn take(&mut self, n: u32) -> usize {
        let v = self.hold & ((1 << n) - 1);
        self.hold >>= n;
        self.n -= n;
        v as usize
    }
    fn overrun(&self) -> bool {
        self.at > self.src.len() + (self.n / 8) as usize
    }
}

/// A Huffman code as one table: the next `max` bits give symbol and length.
struct Codes {
    max: u32,
    table: Vec<u16>,
}

impl Codes {
    fn new(lengths: &[u8]) -> Option<Self> {
        let mut count = [0u32; 16];
        for &l in lengths {
            count[l as usize] += 1;
        }
        count[0] = 0;
        let max = (1..16).rev().find(|&l| count[l] > 0).unwrap_or(1) as u32;
        let mut next = [0u32; 16];
        let mut code = 0;
        for l in 1..16 {
            code = (code + count[l - 1]) << 1;
            next[l] = code;
            if code + count[l] > 1 << l {
                return None;
            }
        }
        let mut table = vec![0u16; 1 << max];
        for (symbol, &l) in lengths.iter().enumerate().filter(|(_, &l)| l > 0) {
            let l = u32::from(l);
            let code = next[l as usize];
            next[l as usize] += 1;
            let first = (code.reverse_bits() >> (32 - l)) as usize;
            for i in (first..table.len()).step_by(1 << l) {
                table[i] = (symbol as u16) << 4 | l as u16;
            }
        }
        Some(Self { max, table })
    }
    #[inline]
    fn next(&self, bits: &mut Bits) -> Option<usize> {
        let e = self.table[(bits.hold & ((1 << self.max) - 1)) as usize];
        if e == 0 {
            return None;
        }
        bits.take(u32::from(e & 15));
        Some(usize::from(e >> 4))
    }
}

const LENGTH: [(u16, u8); 29] = [
    (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2),
    (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0),
];
const DISTANCE: [(u16, u8); 30] = [
    (1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2), (13, 2), (17, 3), (25, 3), (33, 4), (49, 4), (65, 5), (97, 5), (129, 6),
    (193, 6), (257, 7), (385, 7), (513, 8), (769, 8), (1025, 9), (1537, 9), (2049, 10), (3073, 10), (4097, 11), (6145, 11), (8193, 12),
    (12289, 12), (16385, 13), (24577, 13),
];

/// A raw deflate stream (RFC 1951) of exactly `size` bytes; None when it is damaged.
pub fn inflate(src: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(size);
    let mut b = Bits { src, at: 0, hold: 0, n: 0 };
    loop {
        b.fill();
        let last = b.take(1) == 1;
        let (codes, distances) = match b.take(2) {
            0 => {
                let pad = b.n % 8;
                b.take(pad);
                let n = b.take(16);
                b.fill();
                if b.take(16) != n ^ 0xFFFF {
                    return None;
                }
                // The whole bytes held go back.
                let at = b.at - (b.n / 8) as usize;
                out.extend_from_slice(src.get(at..at + n)?);
                (b.at, b.hold, b.n) = (at + n, 0, 0);
                if out.len() > size {
                    return None;
                }
                if last {
                    break;
                }
                continue;
            }
            1 => {
                let mut l = [8u8; 288];
                l[144..256].fill(9);
                l[256..280].fill(7);
                (Codes::new(&l)?, Codes::new(&[5; 30])?)
            }
            2 => {
                let (nl, nd, nc) = (b.take(5) + 257, b.take(5) + 1, b.take(4) + 4);
                let mut l = [0u8; 19];
                for &i in &[16usize, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15][..nc] {
                    b.fill();
                    l[i] = b.take(3) as u8;
                }
                let meta = Codes::new(&l)?;
                let mut l = Vec::with_capacity(320);
                while l.len() < nl + nd {
                    b.fill();
                    let (v, n) = match meta.next(&mut b)? {
                        16 => (*l.last()?, 3 + b.take(2)),
                        17 => (0, 3 + b.take(3)),
                        18 => (0, 11 + b.take(7)),
                        s => (s as u8, 1),
                    };
                    l.resize(l.len() + n, v);
                }
                if l.len() != nl + nd {
                    return None;
                }
                (Codes::new(&l[..nl])?, Codes::new(&l[nl..])?)
            }
            _ => return None,
        };
        loop {
            // At most 15 + 5 + 15 + 13 bits a turn.
            b.fill();
            let s = codes.next(&mut b)?;
            if s < 256 {
                out.push(s as u8);
            } else if s == 256 {
                break;
            } else {
                let (base, extra) = *LENGTH.get(s - 257)?;
                let n = usize::from(base) + b.take(u32::from(extra));
                let (base, extra) = *DISTANCE.get(distances.next(&mut b)?)?;
                let d = usize::from(base) + b.take(u32::from(extra));
                let from = out.len().checked_sub(d)?;
                if d >= n {
                    out.extend_from_within(from..from + n);
                } else {
                    for i in from..from + n {
                        out.push(out[i]);
                    }
                }
            }
            if out.len() > size || b.overrun() {
                return None;
            }
        }
        if last {
            break;
        }
    }
    (out.len() == size && !b.overrun()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::inflate;

    #[test]
    fn stored_fixed_and_damaged_streams() {
        assert_eq!(inflate(&[1, 3, 0, 0xFC, 0xFF, b'a', b'b', b'c'], 3).unwrap(), b"abc");
        // zlib's fixed-code stream of "aaaaaaaaaa".
        let fixed = [0x4B, 0x4C, 0x84, 0x01, 0x00];
        assert_eq!(inflate(&fixed, 10).unwrap(), b"aaaaaaaaaa");
        assert!(inflate(&fixed, 9).is_none());
        assert!(inflate(&fixed[..2], 10).is_none());
        assert!(inflate(&[], 1).is_none());
        assert!(inflate(&[7], 1).is_none());
    }
}
