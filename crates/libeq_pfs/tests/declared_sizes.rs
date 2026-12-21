//! A damaged archive can't make the reader hold more than it carries.
#[allow(dead_code)]
mod common;

use std::io::Read;

use common::{BLOCK_SIZE, Block, MEMBER, archive_declaring, directory, directory_block};
use libeq_pfs::{Error, MAX_FILE_SIZE};

fn corrupt(error: Error) -> String {
    match error {
        Error::CorruptArchive(reason) => reason,
        other => panic!("expected a corrupt archive, got {other}"),
    }
}

#[test]
fn a_directory_that_declares_four_gigabytes_is_an_error() {
    let mut archive = archive_declaring(&[], 0, directory_block(), u32::MAX);
    assert!(corrupt(archive.filenames().unwrap_err()).contains("exceeds the max"));
}

#[test]
fn a_directory_that_lists_more_files_than_an_index_can_is_an_error() {
    let names = vec![0xff; 4];
    let mut archive = common::archive(&[], Block::new(4, &names));
    assert!(corrupt(archive.filenames().unwrap_err()).contains("lists 4294967295 files"));
}

#[test]
fn get_refuses_a_file_over_the_limit_that_a_reader_still_streams() {
    let block = [Block::new(BLOCK_SIZE as u32, &[0x61; BLOCK_SIZE])];
    let size = directory().len() as u32;
    let mut archive = archive_declaring(&block, MAX_FILE_SIZE + 1, directory_block(), size);
    assert!(corrupt(archive.get(MEMBER).unwrap_err()).contains("exceeds the max"));

    let mut first = [0; BLOCK_SIZE];
    let mut reader = archive.get_reader(MEMBER).unwrap().unwrap();
    reader.read_exact(&mut first).unwrap();
    assert_eq!(first, [0x61; BLOCK_SIZE]);
}

#[test]
fn many_empty_blocks_do_not_exhaust_the_stack() {
    const COUNT: usize = 60_000;
    let mut blocks = vec![Block::new(0, b""); COUNT - 1];
    blocks.push(Block::new(7, b"payload"));
    let declared = (COUNT * BLOCK_SIZE) as u32;
    let size = directory().len() as u32;
    let mut archive = archive_declaring(&blocks, declared, directory_block(), size);
    let mut reader = archive.get_reader(MEMBER).unwrap().unwrap();
    let mut data = [0; 7];
    reader.read_exact(&mut data).unwrap();
    assert_eq!(&data, b"payload");
}
