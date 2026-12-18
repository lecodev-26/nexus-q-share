use std::{
    fs,
    io::{Read, Seek, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

const ENCRYPTED_MAGIC: &[u8; 8] = b"NQSHARE1";
const TRANSFER_MAGIC: &[u8; 8] = b"NQTRANS1";
const MAX_ENCRYPTED_SIZE: u64 = 512 * 1024 * 1024 + 8 + 16 + 24 + 16;
const CHUNK_SIZE: usize = 64 * 1024;

/// Sends an already-encrypted NQSHARE1 container over TCP.
/// The transport sends no plaintext or passphrase, only the encrypted file envelope.
pub fn send_encrypted_file(source: &Path, address: &str) -> Result<(), String> {
    let metadata = fs::metadata(source).map_err(|_| "Could not inspect the encrypted file.")?;
    if !metadata.is_file() || metadata.len() < 64 || metadata.len() > MAX_ENCRYPTED_SIZE {
        return Err("Select a valid NEXUS-Q Share encrypted file within the 512 MiB limit.".into());
    }
    let mut file = fs::File::open(source).map_err(|_| "Could not open the encrypted file.")?;
    let mut magic = [0u8; 8];
    file.read_exact(&mut magic)
        .map_err(|_| "Could not read the encrypted file header.")?;
    if &magic != ENCRYPTED_MAGIC {
        return Err("Only NEXUS-Q Share .nqshare files can be sent over LAN.".into());
    }
    file.rewind()
        .map_err(|_| "Could not rewind the encrypted file.")?;
    let mut stream = TcpStream::connect_timeout(
        &address
            .parse()
            .map_err(|_| "Enter a valid receiver address, such as 192.168.1.20:47821.")?,
        Duration::from_secs(15),
    )
    .map_err(
        |_| "Could not connect. Check the receiver address, port, firewall, and shared network.",
    )?;
    stream
        .set_write_timeout(Some(Duration::from_secs(30)))
        .map_err(|_| "Could not configure transfer timeout.")?;
    stream
        .write_all(TRANSFER_MAGIC)
        .map_err(|_| "Could not start the file transfer.")?;
    stream
        .write_all(&metadata.len().to_be_bytes())
        .map_err(|_| "Could not send transfer size.")?;
    let copied = std::io::copy(&mut file.take(metadata.len()), &mut stream)
        .map_err(|_| "Transfer failed while sending encrypted data.")?;
    if copied != metadata.len() {
        return Err("Encrypted file changed or ended unexpectedly during transfer.".into());
    }
    stream
        .flush()
        .map_err(|_| "Could not finish sending the encrypted file.")?;
    Ok(())
}

pub fn receive_encrypted_file(bind_address: &str, destination: &Path) -> Result<(), String> {
    let listener = TcpListener::bind(bind_address)
        .map_err(|_| "Could not open the receiving port. Check the port number and permissions.")?;
    listener
        .set_nonblocking(true)
        .map_err(|_| "Could not configure the receiving socket.")?;
    let deadline = std::time::Instant::now() + Duration::from_secs(120);
    let (mut stream, _) = loop {
        match listener.accept() {
            Ok(connection) => break connection,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if std::time::Instant::now() >= deadline {
                    return Err("Receive timed out after 120 seconds without a connection.".into());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => return Err("Could not accept the incoming connection.".into()),
        }
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .map_err(|_| "Could not configure receive timeout.")?;
    receive_transfer_stream(&mut stream, destination)
}

fn receive_transfer_stream(stream: &mut TcpStream, destination: &Path) -> Result<(), String> {
    let mut header = [0u8; 16];
    stream
        .read_exact(&mut header)
        .map_err(|_| "Invalid or incomplete transfer header.")?;
    if &header[..8] != TRANSFER_MAGIC {
        return Err("Unsupported NEXUS-Q Share LAN transfer format.".into());
    }
    let length = u64::from_be_bytes(
        header[8..16]
            .try_into()
            .map_err(|_| "Invalid transfer size.")?,
    );
    if !(64..=MAX_ENCRYPTED_SIZE).contains(&length) {
        return Err("Incoming encrypted file has an invalid size.".into());
    }
    let mut encrypted_magic = [0u8; 8];
    stream
        .read_exact(&mut encrypted_magic)
        .map_err(|_| "Incoming encrypted file is truncated.")?;
    if &encrypted_magic != ENCRYPTED_MAGIC {
        return Err("Transfer payload is not a NEXUS-Q Share encrypted file.".into());
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut output = options.open(destination).map_err(
        |_| "Could not create the destination file; existing files are never overwritten.",
    )?;
    let result = (|| {
        output
            .write_all(&encrypted_magic)
            .map_err(|_| "Could not write incoming data.")?;
        let mut remaining = length - encrypted_magic.len() as u64;
        let mut buffer = [0u8; CHUNK_SIZE];
        while remaining > 0 {
            let wanted = usize::min(buffer.len(), remaining as usize);
            let count = stream
                .read(&mut buffer[..wanted])
                .map_err(|_| "Transfer interrupted while receiving encrypted data.")?;
            if count == 0 {
                return Err(
                    "Transfer ended before the complete encrypted file arrived.".to_string()
                );
            }
            output
                .write_all(&buffer[..count])
                .map_err(|_| "Could not write incoming encrypted data.")?;
            remaining -= count as u64;
        }
        output
            .sync_all()
            .map_err(|_| "Could not flush the received file to disk.")?;
        Ok(())
    })();
    drop(output);
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};
    use tempfile::tempdir;

    fn transfer_fixture() -> Vec<u8> {
        let mut data = b"NQSHARE1".to_vec();
        data.extend_from_slice(&[0x5a; 16 + 24 + 16]);
        data
    }

    #[test]
    fn receives_valid_encrypted_payload() {
        let dir = tempdir().unwrap();
        let destination = dir.path().join("received.nqshare");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let target = destination.clone();
        let receiver = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            receive_transfer_stream(&mut stream, &target).unwrap();
        });
        let mut client = TcpStream::connect(address).unwrap();
        let payload = transfer_fixture();
        client.write_all(TRANSFER_MAGIC).unwrap();
        client
            .write_all(&(payload.len() as u64).to_be_bytes())
            .unwrap();
        client.write_all(&payload).unwrap();
        drop(client);
        receiver.join().unwrap();
        assert_eq!(fs::read(&destination).unwrap(), payload);
    }

    #[test]
    fn refuses_existing_receive_destination() {
        let dir = tempdir().unwrap();
        let destination = dir.path().join("existing.nqshare");
        fs::write(&destination, b"keep this original file").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let target = destination.clone();
        let receiver = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            receive_transfer_stream(&mut stream, &target)
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(TRANSFER_MAGIC).unwrap();
        client.write_all(&64u64.to_be_bytes()).unwrap();
        client.write_all(ENCRYPTED_MAGIC).unwrap();
        assert!(receiver.join().unwrap().is_err());
        assert_eq!(fs::read(destination).unwrap(), b"keep this original file");
    }

    #[test]
    fn removes_partial_file_after_interrupted_transfer() {
        let dir = tempdir().unwrap();
        let destination = dir.path().join("partial.nqshare");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let target = destination.clone();
        let receiver = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            receive_transfer_stream(&mut stream, &target)
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(TRANSFER_MAGIC).unwrap();
        client.write_all(&64u64.to_be_bytes()).unwrap();
        client.write_all(ENCRYPTED_MAGIC).unwrap();
        drop(client);
        assert!(receiver.join().unwrap().is_err());
        assert!(!destination.exists());
    }

    #[test]
    fn sends_encrypted_container_with_bounded_frame() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("send.nqshare");
        let payload = transfer_fixture();
        fs::write(&source, &payload).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let expected_len = payload.len();
        let receiver = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut header = [0u8; 16];
            stream.read_exact(&mut header).unwrap();
            assert_eq!(&header[..8], TRANSFER_MAGIC);
            assert_eq!(
                u64::from_be_bytes(header[8..].try_into().unwrap()),
                expected_len as u64
            );
            let mut received = vec![0u8; expected_len];
            stream.read_exact(&mut received).unwrap();
            received
        });
        send_encrypted_file(&source, &address).unwrap();
        assert_eq!(receiver.join().unwrap(), payload);
    }

    #[test]
    fn encrypted_file_survives_lan_transfer_and_decrypts() {
        let dir = tempdir().unwrap();
        let plain = dir.path().join("plain.txt");
        let encrypted = dir.path().join("secret.nqshare");
        let received = dir.path().join("received.nqshare");
        let restored = dir.path().join("restored.txt");
        let content = b"private LAN transfer integration test";
        fs::write(&plain, content).unwrap();
        crate::encrypt_file(&plain, &encrypted, b"strong test passphrase").unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let target = received.clone();
        let receiver = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            receive_transfer_stream(&mut stream, &target).unwrap();
        });
        send_encrypted_file(&encrypted, &address).unwrap();
        receiver.join().unwrap();

        crate::decrypt_file(&received, &restored, b"strong test passphrase").unwrap();
        assert_eq!(fs::read(restored).unwrap(), content);
    }

    #[test]
    fn rejects_oversized_transfer_before_creating_output() {
        let dir = tempdir().unwrap();
        let destination = dir.path().join("too-large.nqshare");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let target = destination.clone();
        let receiver = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            receive_transfer_stream(&mut stream, &target)
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(TRANSFER_MAGIC).unwrap();
        client
            .write_all(&(MAX_ENCRYPTED_SIZE + 1).to_be_bytes())
            .unwrap();
        drop(client);
        assert!(receiver.join().unwrap().is_err());
        assert!(!destination.exists());
    }

    #[test]
    fn rejects_invalid_transfer_header_without_output() {
        let dir = tempdir().unwrap();
        let destination = dir.path().join("received.nqshare");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let target = destination.clone();
        let receiver = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            receive_transfer_stream(&mut stream, &target)
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(b"BADMAGIC").unwrap();
        client.write_all(&100u64.to_be_bytes()).unwrap();
        drop(client);
        assert!(receiver.join().unwrap().is_err());
        assert!(!destination.exists());
    }
}
