import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Indonesian persona: Sri Wulandari, guru matematika SMA di Bandung. */
export const PERSONA_EDUCATION_ID: Resume = {
  id: "persona-education-id",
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
      firstName: plain("Sri"),
      lastName: plain("Wulandari"),
      jobTitle: plain("Guru Matematika SMA"),
      email: plain("sri.wulandari@example.com"),
      phone: plain("+6281234500987"),
      city: plain("Bandung"),
      province: plain("Jawa Barat"),
      country: plain("Indonesia"),
    },
    links: [
      {
        id: "persona-education-id-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/sriwulandari",
      },
      {
        id: "persona-education-id-link-youtube",
        platform: "youtube",
        url: "youtube.com/@belajarmatematikabersamarina",
      },
    ],
  },
  sections: [
    {
      id: "persona-education-id-summary",
      type: "summary",
      title: "Ringkasan",
      entries: [
        {
          id: "persona-education-id-summary-1",
          fields: {
            body: prose(
              p(
                t("Guru matematika SMA dengan pengalaman mengajar "),
                b("10 tahun"),
                t(
                  " di kelas X sampai XII, termasuk persiapan Olimpiade Sains Nasional dan UTBK. Terbiasa menyusun ",
                ),
                i("pembelajaran berbasis data"),
                t(
                  " dan Kurikulum Merdeka, sehingga rata-rata nilai ujian siswa naik secara konsisten. Berpengalaman membimbing guru muda, melatih tim olimpiade, dan membuat materi belajar digital yang mudah diakses.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-id-experience",
      type: "experience",
      title: "Pengalaman",
      entries: [
        {
          id: "persona-education-id-experience-1",
          fields: {
            title: plain("Guru Matematika dan Koordinator Kurikulum"),
            company: plain("SMA Negeri 7 Cibaru"),
            location: plain("Bandung, Indonesia"),
            companyContext: plain("Sekolah negeri dengan 980 siswa"),
            website: plain("sman7cibaru.example.com"),
            startDate: plain("Jul 2020"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Mengajar "),
                  b("6 kelas"),
                  t(" matematika wajib dan peminatan, dengan total "),
                  b("210 siswa"),
                  t(" per semester."),
                ),
                li(
                  t("Menaikkan rata-rata nilai Penilaian Akhir Semester dari "),
                  b("68"),
                  t(" menjadi "),
                  b("81"),
                  t(" dalam tiga tahun."),
                ),
                li(
                  t("Menyusun modul ajar Kurikulum Merdeka untuk "),
                  b("14 topik"),
                  t(" yang kini dipakai seluruh guru matematika di sekolah."),
                ),
                li(
                  t("Membimbing "),
                  b("5 guru baru"),
                  t(" melalui observasi kelas dan sesi refleksi bulanan."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-id-experience-2",
          fields: {
            title: plain("Guru Matematika"),
            company: plain("SMP Islam Harapan Bangsa"),
            location: plain("Cimahi, Indonesia"),
            companyContext: plain(""),
            website: plain("harapanbangsa.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jun 2020"),
            description: prose(
              ul(
                li(
                  t("Mengajar matematika kelas VII sampai IX untuk "),
                  b("180 siswa"),
                  t(" setiap tahun ajaran."),
                ),
                li(
                  t("Menyelenggarakan kelas tambahan sore yang membantu "),
                  b("90%"),
                  t(" peserta mencapai nilai di atas KKM."),
                ),
                li(
                  t("Membuat video pembahasan soal di kanal "),
                  link(
                    "Belajar Matematika bersama Sri",
                    "https://youtube.com/@belajarmatematikabersamarina",
                  ),
                  t(" dengan lebih dari 25.000 tayangan."),
                ),
                li(
                  t("Membina tim olimpiade sekolah yang meraih "),
                  b("2 medali"),
                  t(" tingkat kota."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-id-experience-3",
          fields: {
            title: plain("Guru Honorer Matematika"),
            company: plain("SMK Karya Mandiri"),
            location: plain("Bandung, Indonesia"),
            companyContext: plain(""),
            website: plain("karyamandiri.example.com"),
            startDate: plain("Aug 2014"),
            endDate: plain("Jun 2016"),
            description: prose(
              ul(
                li(
                  t(
                    "Mengajar matematika terapan untuk jurusan teknik dan menyusun soal ujian praktik.",
                  ),
                ),
                li(
                  t(
                    "Mengembangkan lembar kerja berbasis kasus industri yang menaikkan keaktifan siswa, dengan kehadiran meningkat ",
                  ),
                  b("12%"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-id-education",
      type: "education",
      title: "Pendidikan",
      entries: [
        {
          id: "persona-education-id-education-1",
          fields: {
            institution: plain("Universitas Pendidikan Nusantara"),
            degree: plain("Magister Pendidikan Matematika"),
            location: plain("Bandung, Indonesia"),
            startDate: plain("2018"),
            endDate: plain("2020"),
            details: prose(
              p(
                t(
                  "Lulus dengan IPK 3,85. Tesis tentang penerapan pembelajaran berbasis masalah untuk topik fungsi kuadrat.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-id-education-2",
          fields: {
            institution: plain("Universitas Pendidikan Nusantara"),
            degree: plain("Sarjana Pendidikan Matematika"),
            location: plain("Bandung, Indonesia"),
            startDate: plain("2010"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "Lulus cum laude dengan IPK 3,72. Aktif sebagai asisten dosen mata kuliah kalkulus.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-id-certifications",
      type: "certifications",
      title: "Sertifikat",
      entries: [
        {
          id: "persona-education-id-certifications-1",
          fields: {
            name: plain("Sertifikat Pendidik"),
            issuer: plain(
              "Kementerian Pendidikan, Kebudayaan, Riset, dan Teknologi",
            ),
            url: plain("sertifikasi.example.com/pendidik"),
          },
        },
        {
          id: "persona-education-id-certifications-2",
          fields: {
            name: plain("Guru Penggerak Angkatan 6"),
            issuer: plain("Balai Guru Penggerak Jawa Barat"),
            url: plain("gurupenggerak.example.com"),
          },
        },
        {
          id: "persona-education-id-certifications-3",
          fields: {
            name: plain("Pelatihan Instruktur Kurikulum Merdeka"),
            issuer: plain("Pusat Pelatihan Guru Nusantara"),
            url: plain("ppgn.example.com/ikm"),
          },
        },
      ],
    },
    {
      id: "persona-education-id-organizations",
      type: "organizations",
      title: "Organisasi",
      entries: [
        {
          id: "persona-education-id-organizations-1",
          fields: {
            role: plain("Pelatih"),
            organization: plain("Tim Olimpiade Matematika SMA Kota Bandung"),
            startDate: plain("Jan 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Melatih "),
                  b("20 siswa"),
                  t(" setiap tahun dan mengantar "),
                  b("3 siswa"),
                  t(" ke tingkat provinsi."),
                ),
                li(
                  t(
                    "Menyusun soal latihan mingguan dan menjalankan simulasi lomba setiap bulan.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-id-organizations-2",
          fields: {
            role: plain("Sekretaris"),
            organization: plain("MGMP Matematika SMA Kota Bandung"),
            startDate: plain("2017"),
            endDate: plain("2020"),
            description: prose(
              ul(
                li(
                  t("Mengatur jadwal pertemuan bulanan untuk "),
                  b("45 guru"),
                  t(" dan mendokumentasikan hasil diskusi."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-id-training",
      type: "custom",
      title: "Pelatihan yang diberikan",
      variant: "list",
      entries: [
        {
          id: "persona-education-id-training-1",
          fields: {
            title: plain("Asesmen Diagnostik Matematika"),
            subtitle: plain("Dinas Pendidikan Provinsi Jawa Barat"),
            startDate: plain("Feb 2024"),
            endDate: plain("Feb 2024"),
            description: prose(
              ul(
                li(
                  t("Lokakarya dua hari untuk "),
                  b("75 guru"),
                  t(" dari 30 sekolah, dengan penilaian peserta 4,7 dari 5."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-id-training-2",
          fields: {
            title: plain("Pembelajaran Matematika dengan GeoGebra"),
            subtitle: plain("MGMP Matematika SMA Kota Bandung"),
            startDate: plain("Aug 2022"),
            endDate: plain("Aug 2022"),
            description: prose(
              ul(
                li(
                  t("Melatih "),
                  b("40 guru"),
                  t(" membuat media interaktif untuk geometri dan fungsi."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-id-skills",
      type: "skills",
      title: "Keahlian",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-id-skills-1",
          fields: {
            name: plain("Perancangan kurikulum"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-id-skills-2",
          fields: {
            name: plain("Matematika SMA dan persiapan UTBK"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-id-skills-3",
          fields: {
            name: plain("Asesmen dan analisis nilai"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-id-skills-4",
          fields: { name: plain("Manajemen kelas"), level: plain("Advanced") },
        },
        {
          id: "persona-education-id-skills-5",
          fields: {
            name: plain("Pembelajaran berdiferensiasi"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-id-skills-6",
          fields: { name: plain("Pembinaan guru"), level: plain("Advanced") },
        },
        {
          id: "persona-education-id-skills-7",
          fields: {
            name: plain("GeoGebra dan Desmos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-id-skills-8",
          fields: {
            name: plain("Microsoft Excel"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-id-skills-9",
          fields: {
            name: plain("Produksi video pembelajaran"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-id-skills-10",
          fields: {
            name: plain("Komunikasi dengan orang tua"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-education-id-languages",
      type: "languages",
      title: "Bahasa",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-id-languages-1",
          fields: { name: plain("Indonesia"), level: plain("Native") },
        },
        {
          id: "persona-education-id-languages-2",
          fields: { name: plain("Sunda"), level: plain("Professional") },
        },
        {
          id: "persona-education-id-languages-3",
          fields: { name: plain("Inggris"), level: plain("Intermediate") },
        },
      ],
    },
  ],
};
