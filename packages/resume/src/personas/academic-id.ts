import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Dr. Nadia Kurniawati, peneliti pascadoktoral di bidang ilmu lingkungan (Indonesia). */
export const PERSONA_ACADEMIC_ID: Resume = {
  id: "persona-academic-id",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "id",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Nadia"),
      lastName: plain("Kurniawati"),
      jobTitle: plain("Peneliti Pascadoktoral, Ilmu Lingkungan"),
      email: plain("nadia.kurniawati@example.com"),
      phone: plain("+6281234560198"),
      city: plain("Bandung"),
      province: plain("Jawa Barat"),
      country: plain("Indonesia"),
    },
    links: [
      {
        id: "persona-academic-id-link-scholar",
        platform: "scholar",
        url: "scholar.google.com/citations?user=nadiakurniawati",
      },
      {
        id: "persona-academic-id-link-orcid",
        platform: "orcid",
        url: "orcid.org/0000-0003-5821-4476",
      },
      {
        id: "persona-academic-id-link-researchgate",
        platform: "researchgate",
        url: "researchgate.net/profile/Nadia-Kurniawati",
      },
    ],
  },
  sections: [
    {
      id: "persona-academic-id-summary",
      type: "summary",
      title: "Ringkasan",
      entries: [
        {
          id: "persona-academic-id-summary-1",
          fields: {
            body: prose(
              p(
                t("Peneliti ilmu lingkungan dengan pengalaman "),
                b("7 tahun"),
                t(" di bidang "),
                b("kualitas air sungai"),
                t(" dan "),
                b("pengelolaan daerah aliran sungai (DAS)"),
                t(" di wilayah tropis. Penulis "),
                b("12 artikel"),
                t(
                  " di jurnal terakreditasi dan jurnal internasional, dengan fokus pada ",
                ),
                i("pemantauan lapangan"),
                t(
                  " dan analisis data yang dapat direproduksi. Terbiasa memimpin tim lapangan, menyusun proposal hibah, dan membimbing mahasiswa pascasarjana.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-id-experience",
      type: "experience",
      title: "Pengalaman",
      entries: [
        {
          id: "persona-academic-id-experience-1",
          fields: {
            title: plain("Peneliti Pascadoktoral"),
            company: plain("Institut Riset Lingkungan Tropis"),
            location: plain("Bandung, Jawa Barat"),
            companyContext: plain(
              "Lembaga riset yang meneliti sungai dan hutan tropis di Pulau Jawa",
            ),
            website: plain("irlt.example.ac.id"),
            startDate: plain("Sep 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Memimpin penelitian "),
                  b("3 tahun"),
                  t(
                    " tentang dampak alih fungsi lahan terhadap kualitas air di ",
                  ),
                  b("18 sub-DAS"),
                  t(" Citarum hulu."),
                ),
                li(
                  t("Membangun jaringan "),
                  b("40 sensor"),
                  t(
                    " yang merekam kualitas air setiap 15 menit dan mengurangi kunjungan sampling manual hingga ",
                  ),
                  b("40%"),
                  t("."),
                ),
                li(
                  t("Menulis "),
                  link(
                    "paket R untuk pembersihan data sensor",
                    "https://github.com/nadiakurniawati/sungaibersih",
                  ),
                  t(" yang kini dipakai "),
                  b("7 kelompok riset"),
                  t("."),
                ),
                li(
                  t("Menggalang dana lanjutan sebesar "),
                  b("Rp1,2 miliar"),
                  t(" sebagai anggota peneliti pada dua proposal hibah."),
                ),
                li(
                  t("Membimbing "),
                  b("4 mahasiswa magister"),
                  t(
                    " dan mengampu lokakarya metode lapangan tahunan untuk 20 peserta.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-id-experience-2",
          fields: {
            title: plain("Asisten Peneliti"),
            company: plain(
              "Universitas Nusantara Raya, Fakultas Ilmu Bumi dan Lingkungan",
            ),
            location: plain("Bandung, Jawa Barat"),
            companyContext: plain(""),
            website: plain("unara.example.ac.id"),
            startDate: plain("Aug 2016"),
            endDate: plain("Aug 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Meneliti pengaruh limbah domestik terhadap sungai perkotaan di ",
                  ),
                  b("10 lokasi"),
                  t(" selama "),
                  b("3 musim hujan"),
                  t("."),
                ),
                li(
                  t("Menganalisis "),
                  b("6.000+ sampel air"),
                  t(
                    " dan memangkas waktu pengolahan data dari 3 hari menjadi ",
                  ),
                  b("5 jam"),
                  t(" dengan skrip otomatis."),
                ),
                li(
                  t("Mempresentasikan hasil di "),
                  b("6 konferensi nasional"),
                  t(" dan 2 konferensi internasional."),
                ),
                li(
                  t("Melatih "),
                  b("12 mahasiswa sarjana"),
                  t(" dalam teknik sampling dan keselamatan laboratorium."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-id-experience-3",
          fields: {
            title: plain("Staf Laboratorium Kualitas Air"),
            company: plain("Balai Pengujian Lingkungan Priangan"),
            location: plain("Bandung, Jawa Barat"),
            companyContext: plain(""),
            website: plain("bpl-priangan.example.go.id"),
            startDate: plain("Jul 2014"),
            endDate: plain("Jul 2016"),
            description: prose(
              ul(
                li(
                  t("Menguji "),
                  b("300+ sampel"),
                  t(" air per bulan sesuai prosedur baku mutu laboratorium."),
                ),
                li(
                  t("Menurunkan kesalahan pelabelan sampel sebesar "),
                  b("50%"),
                  t(" lewat label barcode dan buku catatan bersama."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-id-education",
      type: "education",
      title: "Pendidikan",
      entries: [
        {
          id: "persona-academic-id-education-1",
          fields: {
            institution: plain("Universitas Nusantara Raya"),
            degree: plain("S3 Ilmu Lingkungan (Doktor)"),
            location: plain("Bandung, Jawa Barat"),
            startDate: plain("2016"),
            endDate: plain("2022"),
            details: prose(
              p(
                t("Disertasi: "),
                i(
                  "Pengaruh alih fungsi lahan terhadap beban nutrien di sungai urban tropis",
                ),
                t(
                  ". Promotor: Prof. Dr. Hendra Wirakusuma. Penerima beasiswa pendidikan pascasarjana.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-id-education-2",
          fields: {
            institution: plain("Universitas Nusantara Raya"),
            degree: plain("S2 Ilmu Lingkungan (Magister)"),
            location: plain("Bandung, Jawa Barat"),
            startDate: plain("2012"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "Tesis tentang pemodelan kualitas air di sungai kecil. Lulus dengan predikat cum laude.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-id-education-3",
          fields: {
            institution: plain("Universitas Pasundan Timur"),
            degree: plain("S1 Teknik Lingkungan"),
            location: plain("Bandung, Jawa Barat"),
            startDate: plain("2008"),
            endDate: plain("2012"),
            details: prose(
              p(
                t(
                  "Lulus dengan IPK 3,85. Aktif sebagai asisten praktikum kimia lingkungan.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-id-publications",
      type: "custom",
      title: "Publikasi",
      variant: "list",
      entries: [
        {
          id: "persona-academic-id-publications-1",
          fields: {
            title: plain(
              "Dampak alih fungsi lahan terhadap beban nitrogen di sub-DAS tropis",
            ),
            subtitle: plain("Jurnal Hidrologi dan Lingkungan Tropis"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("Penulis pertama. Telah dikutip "), b("31 kali"), t(".")),
            ),
          },
        },
        {
          id: "persona-academic-id-publications-2",
          fields: {
            title: plain(
              "Jaringan sensor murah untuk pemantauan kualitas air sungai berkelanjutan",
            ),
            subtitle: plain("Tropical Water Monitoring Journal"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Ditulis bersama 5 kolaborator. Lihat "),
                link("dataset terbuka", "https://example.com/data/sungai"),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-id-publications-3",
          fields: {
            title: plain(
              "Beban nutrien limbah domestik pada sungai perkotaan Jawa Barat",
            ),
            subtitle: plain("Jurnal Teknik Lingkungan Nusantara"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              p(t("Penulis pertama. Berdasarkan disertasi doktoral.")),
            ),
          },
        },
        {
          id: "persona-academic-id-publications-4",
          fields: {
            title: plain(
              "Pemodelan kualitas air pada sungai kecil dengan data terbatas",
            ),
            subtitle: plain("Jurnal Ilmu Lingkungan Indonesia"),
            startDate: plain("2015"),
            endDate: plain("2015"),
            description: prose(p(t("Penulis kedua, dari tesis magister."))),
          },
        },
      ],
    },
    {
      id: "persona-academic-id-grants",
      type: "custom",
      title: "Hibah dan penghargaan",
      variant: "list",
      entries: [
        {
          id: "persona-academic-id-grants-1",
          fields: {
            title: plain("Hibah Penelitian Pascadoktoral"),
            subtitle: plain("Badan Riset dan Inovasi Lingkungan"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(
                b("Rp650 juta"),
                t(" selama 3 tahun untuk penelitian kualitas air sub-DAS."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-id-grants-2",
          fields: {
            title: plain("Presentasi Terbaik Mahasiswa Doktor"),
            subtitle: plain("Simposium Nasional Ilmu Lingkungan"),
            startDate: plain("2020"),
            endDate: plain("2020"),
            description: prose(
              p(t("Terpilih dari "), b("90"), t(" presentasi mahasiswa.")),
            ),
          },
        },
        {
          id: "persona-academic-id-grants-3",
          fields: {
            title: plain("Beasiswa Pendidikan Pascasarjana"),
            subtitle: plain("Kementerian Pendidikan Tinggi"),
            startDate: plain("2016"),
            endDate: plain("2016"),
            description: prose(
              p(t("Pendanaan penuh selama tiga tahun untuk studi doktoral.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-id-organizations",
      type: "organizations",
      title: "Pengajaran dan pengabdian",
      entries: [
        {
          id: "persona-academic-id-organizations-1",
          fields: {
            role: plain("Mitra Bestari"),
            organization: plain("Jurnal Hidrologi dan Lingkungan Tropis"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Menelaah "),
                  b("11 naskah"),
                  t(" tentang kualitas air dan pengelolaan DAS."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-id-organizations-2",
          fields: {
            role: plain("Asisten Dosen"),
            organization: plain(
              "Universitas Nusantara Raya, Analisis Data Lingkungan",
            ),
            startDate: plain("2017"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Mengajar praktikum R untuk "),
                  b("70 mahasiswa"),
                  t(" per tahun dan menyusun ulang modul latihan."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-id-skills",
      type: "skills",
      title: "Keahlian",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-id-skills-1",
          fields: { name: plain("R dan tidyverse"), level: plain("Expert") },
        },
        {
          id: "persona-academic-id-skills-2",
          fields: {
            name: plain("Python (pandas, scikit-learn)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-id-skills-3",
          fields: {
            name: plain("Pemodelan statistik"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-id-skills-4",
          fields: {
            name: plain("Analisis kimia air dan laboratorium"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-id-skills-5",
          fields: {
            name: plain("SIG (QGIS, ArcGIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-id-skills-6",
          fields: {
            name: plain("Jaringan sensor dan instrumen lapangan"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-id-skills-7",
          fields: {
            name: plain("Penulisan proposal hibah"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-id-skills-8",
          fields: { name: plain("Penulisan ilmiah"), level: plain("Expert") },
        },
        {
          id: "persona-academic-id-skills-9",
          fields: {
            name: plain("Riset yang dapat direproduksi (Git, Quarto)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-id-skills-10",
          fields: {
            name: plain("Bimbingan mahasiswa"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-academic-id-languages",
      type: "languages",
      title: "Bahasa",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-id-languages-1",
          fields: { name: plain("Bahasa Indonesia"), level: plain("Native") },
        },
        {
          id: "persona-academic-id-languages-2",
          fields: {
            name: plain("Bahasa Inggris"),
            level: plain("Professional"),
          },
        },
        {
          id: "persona-academic-id-languages-3",
          fields: { name: plain("Bahasa Sunda"), level: plain("Intermediate") },
        },
      ],
    },
  ],
};
