use std::{fs::OpenOptions, io::{Read, Seek, SeekFrom, Write}};
use std::path::Path;

pub const PAGE_SIZE: usize = 4096;

#[derive(Debug)]
pub enum DatabaseError{

    Io(std::io::Error),
    InvalidRead,
    InvalidWrite,
   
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