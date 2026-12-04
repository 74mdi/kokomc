//! Minimal NBT tree (big-endian, uncompressed) used by the servers.dat editor.
//! It keeps every tag it does not understand, so saving never drops a field.

use crate::CoreError;

#[derive(Debug, Clone, PartialEq)]
pub enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<i8>),
    String(String),
    /// Element type id and items.
    List(u8, Vec<Tag>),
    Compound(Vec<(String, Tag)>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

impl Tag {
    fn id(&self) -> u8 {
        match self {
            Tag::Byte(_) => 1,
            Tag::Short(_) => 2,
            Tag::Int(_) => 3,
            Tag::Long(_) => 4,
            Tag::Float(_) => 5,
            Tag::Double(_) => 6,
            Tag::ByteArray(_) => 7,
            Tag::String(_) => 8,
            Tag::List(..) => 9,
            Tag::Compound(_) => 10,
            Tag::IntArray(_) => 11,
            Tag::LongArray(_) => 12,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Tag> {
        match self {
            Tag::Compound(v) => v.iter().find(|(k, _)| k == key).map(|(_, t)| t),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Tag::String(s) => Some(s),
            _ => None,
        }
    }

    /// Set or add a key on a compound.
    pub fn set(&mut self, key: &str, val: Tag) {
        if let Tag::Compound(v) = self {
            match v.iter_mut().find(|(k, _)| k == key) {
                Some((_, t)) => *t = val,
                None => v.push((key.to_string(), val)),
            }
        }
    }
}

struct Rd<'a>(&'a [u8], usize);

fn bad(m: &str) -> CoreError {
    CoreError::Invalid(format!("bad nbt: {m}"))
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], CoreError> {
        let end = self
            .1
            .checked_add(n)
            .filter(|e| *e <= self.0.len())
            .ok_or_else(|| bad("truncated"))?;
        let s = &self.0[self.1..end];
        self.1 = end;
        Ok(s)
    }
    fn arr<const N: usize>(&mut self) -> Result<[u8; N], CoreError> {
        let mut a = [0u8; N];
        a.copy_from_slice(self.take(N)?);
        Ok(a)
    }
    fn u16(&mut self) -> Result<u16, CoreError> {
        Ok(u16::from_be_bytes(self.arr::<2>()?))
    }
    fn i32(&mut self) -> Result<i32, CoreError> {
        Ok(i32::from_be_bytes(self.arr::<4>()?))
    }
    fn len(&mut self, elem: usize) -> Result<usize, CoreError> {
        let n = self.i32()?;
        let n = usize::try_from(n).map_err(|_| bad("negative length"))?;
        // Never allocate more than the input could possibly hold.
        if n.saturating_mul(elem.max(1)) > self.0.len() - self.1 {
            return Err(bad("length past the end"));
        }
        Ok(n)
    }
    fn string(&mut self) -> Result<String, CoreError> {
        let n = self.u16()? as usize;
        Ok(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
    fn tag(&mut self, id: u8, depth: u32) -> Result<Tag, CoreError> {
        if depth > 64 {
            return Err(bad("nested too deep"));
        }
        Ok(match id {
            1 => Tag::Byte(self.take(1)?[0] as i8),
            2 => Tag::Short(self.u16()? as i16),
            3 => Tag::Int(self.i32()?),
            4 => Tag::Long(i64::from_be_bytes(self.arr::<8>()?)),
            5 => Tag::Float(f32::from_be_bytes(self.arr::<4>()?)),
            6 => Tag::Double(f64::from_be_bytes(self.arr::<8>()?)),
            7 => {
                let n = self.len(1)?;
                Tag::ByteArray(self.take(n)?.iter().map(|b| *b as i8).collect())
            }
            8 => Tag::String(self.string()?),
            9 => {
                let t = self.take(1)?[0];
                let n = self.len(1)?;
                if t == 0 && n > 0 {
                    return Err(bad("list of end tags"));
                }
                let mut v = Vec::with_capacity(n.min(1024));
                for _ in 0..n {
                    v.push(self.tag(t, depth + 1)?);
                }
                Tag::List(t, v)
            }
            10 => {
                let mut v = Vec::new();
                loop {
                    let t = self.take(1)?[0];
                    if t == 0 {
                        break;
                    }
                    let k = self.string()?;
                    v.push((k, self.tag(t, depth + 1)?));
                }
                Tag::Compound(v)
            }
            11 => {
                let n = self.len(4)?;
                Tag::IntArray((0..n).map(|_| self.i32()).collect::<Result<_, _>>()?)
            }
            12 => {
                let n = self.len(8)?;
                Tag::LongArray(
                    (0..n)
                        .map(|_| Ok(i64::from_be_bytes(self.arr::<8>()?)))
                        .collect::<Result<_, CoreError>>()?,
                )
            }
            _ => return Err(bad("unknown tag type")),
        })
    }
}

/// Parse an uncompressed NBT file: returns the root name and tree.
pub fn parse(bytes: &[u8]) -> Result<(String, Tag), CoreError> {
    let mut r = Rd(bytes, 0);
    let id = r.take(1)?[0];
    if id != 10 {
        return Err(bad("root is not a compound"));
    }
    let name = r.string()?;
    Ok((name, r.tag(10, 0)?))
}

fn put_str(o: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    o.extend_from_slice(&(b.len().min(65535) as u16).to_be_bytes());
    o.extend_from_slice(&b[..b.len().min(65535)]);
}

fn write_tag(o: &mut Vec<u8>, t: &Tag) {
    match t {
        Tag::Byte(v) => o.push(*v as u8),
        Tag::Short(v) => o.extend_from_slice(&v.to_be_bytes()),
        Tag::Int(v) => o.extend_from_slice(&v.to_be_bytes()),
        Tag::Long(v) => o.extend_from_slice(&v.to_be_bytes()),
        Tag::Float(v) => o.extend_from_slice(&v.to_be_bytes()),
        Tag::Double(v) => o.extend_from_slice(&v.to_be_bytes()),
        Tag::ByteArray(v) => {
            o.extend_from_slice(&(v.len() as i32).to_be_bytes());
            o.extend(v.iter().map(|b| *b as u8));
        }
        Tag::String(s) => put_str(o, s),
        Tag::List(id, v) => {
            o.push(if v.is_empty() && *id == 0 { 0 } else { *id });
            o.extend_from_slice(&(v.len() as i32).to_be_bytes());
            v.iter().for_each(|x| write_tag(o, x));
        }
        Tag::Compound(v) => {
            for (k, x) in v {
                o.push(x.id());
                put_str(o, k);
                write_tag(o, x);
            }
            o.push(0);
        }
        Tag::IntArray(v) => {
            o.extend_from_slice(&(v.len() as i32).to_be_bytes());
            v.iter().for_each(|x| o.extend_from_slice(&x.to_be_bytes()));
        }
        Tag::LongArray(v) => {
            o.extend_from_slice(&(v.len() as i32).to_be_bytes());
            v.iter().for_each(|x| o.extend_from_slice(&x.to_be_bytes()));
        }
    }
}

pub fn write(name: &str, root: &Tag) -> Vec<u8> {
    let mut o = vec![10];
    put_str(&mut o, name);
    write_tag(&mut o, root);
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_tag_kind() {
        let t = Tag::Compound(vec![
            ("b".into(), Tag::Byte(-3)),
            ("s".into(), Tag::Short(7)),
            ("i".into(), Tag::Int(70000)),
            ("l".into(), Tag::Long(1 << 40)),
            ("f".into(), Tag::Float(1.5)),
            ("d".into(), Tag::Double(2.5)),
            ("ba".into(), Tag::ByteArray(vec![1, -1])),
            ("str".into(), Tag::String("héllo".into())),
            ("li".into(), Tag::List(3, vec![Tag::Int(1), Tag::Int(2)])),
            ("empty".into(), Tag::List(0, vec![])),
            ("c".into(), Tag::Compound(vec![("x".into(), Tag::Int(1))])),
            ("ia".into(), Tag::IntArray(vec![1, 2])),
            ("la".into(), Tag::LongArray(vec![9])),
        ]);
        let bytes = write("", &t);
        let (n, back) = parse(&bytes).unwrap();
        assert_eq!(n, "");
        assert_eq!(back, t);
    }

    #[test]
    fn garbage_is_an_error_not_a_panic() {
        assert!(parse(&[]).is_err());
        assert!(parse(&[10, 0, 0, 9, 0, 0, 0xff, 0xff, 0xff, 0xff]).is_err());
        assert!(parse(&[10, 0, 0, 7, 0x7f, 0xff, 0xff, 0xff]).is_err());
        for n in 0..40 {
            let _ = parse(&vec![0xab; n]);
        }
    }
}
