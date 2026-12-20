use std::io;

//Data buku tidak pernah berubah -> const
const JUMLAH: usize = 5;
// Cetakan (formulir) untuk satu buku
struct Buku {
    judul: &'static str,
    penulis: &'static str,
    tahun: u16,
}
const KATALOG: [Buku; JUMLAH] = [
    Buku {
        judul: "Laskar Pelangi",
        penulis: "Andrea Hirata",
        tahun: 2005,
    },
    Buku {
        judul: "Bumi Manusia",
        penulis: "Pramoedya",
        tahun: 1980,
    },
    Buku {
        judul: "Ronggeng Dukuh Paruk",
        penulis: "Ahmad Tohari",
        tahun: 1982,
    },
    Buku {
        judul: "Negeri 5 Menara",
        penulis: "A. Fuadi",
        tahun: 2009,
    },
    Buku {
        judul: "Cantik Itu Luka",
        penulis: "Eka Kurniawan",
        tahun: 2002,
    },
];

fn tampilkan(dipinjam: &[bool; JUMLAH]) {
    for i in 0..JUMLAH {
        let buku = &KATALOG[i];
        let status = if dipinjam[i] { "Dipinjam" } else { "Tersedia" };
        println!(
            "{}. {} - {} ({}) [{}]",
            i + 1,
            buku.judul,
            buku.penulis,
            buku.tahun,
            status
        );
    }
}

fn pinjam(dipinjam: &mut [bool; JUMLAH], nomor: usize) {
    if nomor == 0 || nomor > JUMLAH {
        println!("Nomor {nomor} tidak ada");
        return;
    }

    let i = nomor - 1;
    if dipinjam[i] {
        println!("Maaf, \"{}\" sedang dipinjam.", KATALOG[i].judul);
    } else {
        dipinjam[i] = true;
        println!("Berhasil meminjam \"{}\".", KATALOG[i].judul);
    }
}

fn kembalikan(dipinjam: &mut [bool; JUMLAH], nomor: usize) {
    if nomor == 0 || nomor > JUMLAH {
        println!("Nomor {nomor} tidak ada");
        return;
    }

    let i = nomor - 1;
    if !dipinjam[i] {
        println!("\"{}\" tidak sedang dipinjam.", KATALOG[i].judul);
    } else {
        dipinjam[i] = false;
        println!("Terimakasih \"{}\" sudah kembali.", KATALOG[i].judul);
    }
}

fn baca_nomor() -> usize {
    println!("Nomor buku (1-{JUMLAH}):");
    let mut teks = String::new();
    io::stdin().read_line(&mut teks).expect("gagal membaca");
    teks.trim().parse().unwrap_or(0)
}

fn main() {
    let mut dipinjam = [false; JUMLAH];
    loop {
        println!("\n1) Daftar  2) Pinjam  3) Kembalikan  0) Keluar");
        let mut pilihan = String::new();
        io::stdin().read_line(&mut pilihan).expect("gagal membaca");
        match pilihan.trim() {
            "1" => tampilkan(&dipinjam),
            "2" => pinjam(&mut dipinjam, baca_nomor()),
            "3" => kembalikan(&mut dipinjam, baca_nomor()),
            "0" => break,
            _ => println!("Pilihan tidak dikenal."),
        }
    }
}
