use std::io::{Error, ErrorKind};

fn main() {
    let kinds = [
        ErrorKind::NotFound, ErrorKind::PermissionDenied, ErrorKind::ConnectionRefused, ErrorKind::ConnectionReset,
        ErrorKind::HostUnreachable, ErrorKind::NetworkUnreachable, ErrorKind::ConnectionAborted, ErrorKind::NotConnected,
        ErrorKind::AddrInUse, ErrorKind::AddrNotAvailable, ErrorKind::NetworkDown, ErrorKind::BrokenPipe,
        ErrorKind::AlreadyExists, ErrorKind::WouldBlock, ErrorKind::NotADirectory, ErrorKind::IsADirectory,
        ErrorKind::DirectoryNotEmpty, ErrorKind::ReadOnlyFilesystem, ErrorKind::StaleNetworkFileHandle,
        ErrorKind::InvalidInput, ErrorKind::InvalidData, ErrorKind::TimedOut, ErrorKind::WriteZero, ErrorKind::StorageFull,
        ErrorKind::NotSeekable, ErrorKind::QuotaExceeded, ErrorKind::FileTooLarge, ErrorKind::ResourceBusy,
        ErrorKind::ExecutableFileBusy, ErrorKind::Deadlock, ErrorKind::CrossesDevices, ErrorKind::TooManyLinks,
        ErrorKind::InvalidFilename, ErrorKind::ArgumentListTooLong, ErrorKind::Interrupted, ErrorKind::Unsupported,
        ErrorKind::UnexpectedEof, ErrorKind::OutOfMemory, ErrorKind::Other,
    ];
    for kind in kinds {
        let error = Error::from(kind);
        println!("{:?}: {} | {} | {:?}", kind, kind, error, error);
    }
    for code in [1, 2, 5, 11, 12, 13, 16, 17, 18, 20, 21, 22, 26, 27, 28, 30, 32, 36, 39, 40, 110, 111, 9999] {
        let error = Error::from_raw_os_error(code);
        println!("{} => {:?} / {}", code, error.kind(), error);
    }
    let custom = Error::new(ErrorKind::Other, "custom message");
    println!("{} {:?} {:?}", custom, custom, custom.raw_os_error());
    println!("{}", custom.get_ref().is_some());
}
