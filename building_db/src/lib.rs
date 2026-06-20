
use std::{fs::OpenOptions, io::{Read, Seek, SeekFrom, Write}}; 
use std::path::Path;


pub const PAGE_SIZE: usize = 4096;

// this represents the 16 bytes for the fields that slotted page holds
const HEADER_SIZE: usize = 16; 
// this represents the 4 bytes that 
const SLOT_SIZE: usize = 4;



#[derive(Debug)]
pub enum DatabaseError{

    Io(std::io::Error),
    InvalidRead,
    InvalidWrite,
    Corruption,
    PageFull,
   
}



impl From<std::io::Error> for DatabaseError{
    fn from(e: std::io::Error) -> Self {
        DatabaseError::Io(e)
    }
}
pub struct Page {

  pub page_id:u64,
  pub log_sn: u32,
  pub data: [u8;PAGE_SIZE],

}

// this will live inside the 4096 bytes
// hence why it is borrowing it
pub struct SlottedPage<'a> {
    bytes: &'a mut [u8], 

}

impl <'a> SlottedPage<'a> {

/// Stamps a fresh, empty slotted-page header into `bytes` and returns a view over it.
///
/// Think "format a blank page": it writes the four header fields so the page reads
/// back as valid and empty — page id set, 0 records, free space running to the very end.
///
/// # Errors
/// - [`DatabaseError::Corruption`] if `bytes.len() != PAGE_SIZE` (a page must be exactly one block).
pub fn init(bytes: &'a mut [u8], page_id: u64) -> Result<Self, DatabaseError> {
    // A wrong-sized buffer isn't a real page. Reject it here so every accessor
    // below can safely assume the header bytes (0..16) exist.
    if bytes.len() != PAGE_SIZE {
        return Err(DatabaseError::Corruption);
    }

    // Take the buffer as a SlottedPage view. After this move we write through
    // `page.bytes` (the local name `bytes` is gone — it moved into the struct).
    let mut page = SlottedPage { bytes };

    // page_id and lsn are written once, at creation, so they need no setter.
    // Each write is: int -> little-endian bytes -> copy into its header range.
    page.bytes[0..8].copy_from_slice(&page_id.to_le_bytes()); //  [0..8)  page_id
    page.bytes[8..12].copy_from_slice(&0u32.to_le_bytes());   //  [8..12) lsn (M6 seam, unused)

    // 0 records yet; free_end = PAGE_SIZE because the data region is empty and
    // grows downward from the end (the first insert will pull it back by record_len).
    page.set_slot_count(0);
    page.set_free_end(PAGE_SIZE as u16);

    Ok(page)
}

pub fn insert(&mut self, record: &[u8]) -> Result<u16, DatabaseError> {

        let free_end = self.free_end() as usize;
        let slot_id  = self.slot_count();
        let free_space = free_end- (HEADER_SIZE + slot_id as usize  * SLOT_SIZE);
        let needed = record.len() + SLOT_SIZE;
        if  free_space < needed{
            return Err(DatabaseError::PageFull);
        }

       let new_offset = free_end - record.len(); 

       self.bytes[new_offset..free_end].copy_from_slice(record); 
       let slot_offset = HEADER_SIZE + (slot_id as usize * SLOT_SIZE);

       self.bytes[slot_offset..slot_offset + 2].copy_from_slice(&(new_offset as u16).to_le_bytes());
       self.bytes[slot_offset + 2..slot_offset + 4].copy_from_slice(&(record.len() as u16).to_le_bytes());

    self.set_free_end(new_offset as u16);
    self.set_slot_count(slot_id + 1);
    Ok(slot_id)


}
pub fn get(&self, slot_id: u16) -> Result<&[u8], DatabaseError>{
    todo!()
}

/// Writes the free-space boundary into the header (bytes 14..16, little-endian).
pub fn set_free_end(&mut self, n: u16) {
    self.bytes[14..16].copy_from_slice(&n.to_le_bytes());
}

pub fn free_end(&self)-> u16{
     u16::from_le_bytes([self.bytes[14], self.bytes[15]])
}

pub fn page_id(&self)-> u64{
u64::from_le_bytes([
    self.bytes[0], self.bytes[1], self.bytes[2], self.bytes[3],
    self.bytes[4], self.bytes[5], self.bytes[6], self.bytes[7],
])

}

pub fn slot_count(&self) -> u16{
   
  let slot_count = u16::from_le_bytes([self.bytes[12], self.bytes[13]]);
   
  slot_count
}


/// Writes the live record count into the header (bytes 12..14, little-endian).
pub fn set_slot_count(&mut self, n: u16) {
    // The exact mirror of `slot_count`: encode the u16 to 2 little-endian bytes,
    // then copy them into the 2-byte header range. A setter only *writes* — it
    // takes the new value `n`, returns nothing, and never reads.
    self.bytes[12..14].copy_from_slice(&n.to_le_bytes());
}

}



pub struct DiskManager {

    file_page: std::fs::File,


}

impl DiskManager {

        // the user will pass in a buffer
        // we protect it by making sure what they pass in is equal to the page size
        pub fn read_page(&mut self, page_id: u64, buf: &mut [u8])->Result<(),DatabaseError> {

           if buf.len() !=  PAGE_SIZE{
             return Err(DatabaseError::InvalidRead);
           }

           let offset:u64 = page_id * PAGE_SIZE as u64;
           
           self.file_page.seek(SeekFrom::Start(offset))?;
           self.file_page.read_exact(buf)?;
           Ok(())

        }

        pub fn open(path: &std::path::Path)->Result<DiskManager,DatabaseError> {

           let file = OpenOptions::new()
           .read(true)
           .write(true)
           .create(true)
           .open(path)?;

            Ok(DiskManager{file_page: file})
        }
        pub fn write_page(&mut self, page_id: u64, buf: &[u8])->Result<(), DatabaseError>{

                if buf.len() != PAGE_SIZE {
                    return Err(DatabaseError::InvalidWrite);
                }
                
                let offset:u64 = page_id * PAGE_SIZE as u64;
                self.file_page.seek(SeekFrom::Start(offset))?;
                self.file_page.write_all(buf)?;
                Ok(())
        }



}


#[cfg(test)]

    mod test {


use super::*;

        #[test]

       fn write_then_read_round_trip() -> Result<(), DatabaseError>{

           let path_str: &str = "throwaway.db";
           let path: &Path = Path::new(path_str);
           let mut  dm  = DiskManager::open(path)?;
           let write_buf = [0xABu8; PAGE_SIZE];
           dm.write_page(0,&write_buf)?;
           let mut read_buf =[0u8;PAGE_SIZE];
           dm.read_page(0,&mut read_buf)?;
           assert_eq!(write_buf,read_buf);
            Ok(())
       }

    }