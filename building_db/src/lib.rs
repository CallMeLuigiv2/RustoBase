use std::path;



pub const PAGE_SIZE: usize = 4096;

#[derive(Debug)]
pub enum DatabaseError{

    Io(std::io::Error),
    InvalidRead,
    InvalidWrite,
   
}

impl From<std::io::Error> for DatabaseError{
    fn from(e: std::io::Error) -> Self {

            todo!()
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

        pub fn read_page(&mut self, page_id: u64, buf: &mut [u8])->Result<(),DatabaseError> {
            todo!()
        }

        pub fn open(path: &std::path::Path)->Result<DiskManager,DatabaseError> {

            todo!()
        }
        pub fn write_page(&mut self, page_id: u64, buf: &mut [u8])->Result<(), DatabaseError>{
            todo!()
        }


}