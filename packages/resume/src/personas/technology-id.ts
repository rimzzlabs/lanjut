import { b, i, li, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Indonesian persona: Dewi Anggraini, Data Scientist (Bandung). */
export const PERSONA_TECHNOLOGY_ID: Resume = {
  id: "persona-technology-id",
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
      firstName: plain("Dewi"),
      lastName: plain("Anggraini"),
      jobTitle: plain("Data Scientist"),
      email: plain("dewi.anggraini@example.com"),
      phone: plain("+6281234560198"),
      city: plain("Bandung"),
      province: plain("Jawa Barat"),
      country: plain("Indonesia"),
    },
    links: [
      {
        id: "persona-technology-id-link-github",
        platform: "github",
        url: "github.com/dewianggraini",
      },
      {
        id: "persona-technology-id-link-kaggle",
        platform: "kaggle",
        url: "kaggle.com/dewianggraini",
      },
      {
        id: "persona-technology-id-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/dewianggraini",
      },
    ],
  },
  sections: [
    {
      id: "persona-technology-id-summary",
      type: "summary",
      title: "Ringkasan",
      entries: [
        {
          id: "persona-technology-id-summary-1",
          fields: {
            body: prose(
              p(
                t("Data scientist dengan pengalaman "),
                b("6 tahun"),
                t(
                  " mengolah data transaksi dan perilaku pengguna menjadi model yang dipakai di produksi. Menguasai ",
                ),
                b("Python"),
                t(", "),
                b("SQL"),
                t(", dan "),
                i("machine learning terapan"),
                t(
                  " untuk e-commerce, logistik, dan perbankan. Terbiasa menjelaskan hasil analisis kepada tim bisnis dan mengawal model sampai dipantau di produksi.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-id-experience",
      type: "experience",
      title: "Pengalaman",
      entries: [
        {
          id: "persona-technology-id-experience-1",
          fields: {
            title: plain("Senior Data Scientist"),
            company: plain("PT Nusantara Dagang Digital"),
            location: plain("Bandung, Indonesia"),
            companyContext: plain(
              "Marketplace dengan 3 juta pengguna aktif bulanan",
            ),
            website: plain("nusantaradagang.example.com"),
            startDate: plain("Apr 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Membangun model rekomendasi produk yang menaikkan rasio klik sebesar ",
                  ),
                  b("14%"),
                  t(" dan nilai keranjang rata-rata sebesar "),
                  b("8%"),
                  t("."),
                ),
                li(
                  t("Merancang model deteksi penipuan pesanan dengan presisi "),
                  b("93%"),
                  t(", menekan kerugian sekitar "),
                  b("Rp2,4 miliar"),
                  t(" per tahun."),
                ),
                li(
                  t("Menyusun kerangka pengujian A/B yang dipakai "),
                  b("6"),
                  t(
                    " tim produk, memangkas waktu analisis dari 5 hari menjadi ",
                  ),
                  b("1 hari"),
                  t("."),
                ),
                li(
                  t(
                    "Memindahkan pelatihan model ke pipeline terjadwal di Airflow, sehingga rilis ulang model turun dari 2 minggu menjadi ",
                  ),
                  b("2 hari"),
                  t("."),
                ),
                li(
                  t("Membimbing "),
                  b("3"),
                  t(" analis junior dan menetapkan standar dokumentasi model."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-id-experience-2",
          fields: {
            title: plain("Data Scientist"),
            company: plain("Sinar Logistik Teknologi"),
            location: plain("Jakarta, Indonesia"),
            companyContext: plain(""),
            website: plain("sinarlogistik.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Mar 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Membuat model prediksi waktu tiba paket dengan galat rata-rata di bawah ",
                  ),
                  b("25 menit"),
                  t(", akurasi naik dari 70% menjadi "),
                  b("91%"),
                  t("."),
                ),
                li(
                  t(
                    "Mengoptimalkan rute kurir dengan heuristik dan data historis, menghemat biaya bahan bakar sebesar ",
                  ),
                  b("12%"),
                  t("."),
                ),
                li(
                  t("Membangun dashboard operasional di Metabase untuk "),
                  b("20"),
                  t(" kepala gudang."),
                ),
                li(
                  t("Menulis pengecekan "),
                  i("kualitas data"),
                  t(" yang menangkap "),
                  b("9"),
                  t(" masalah dari sistem sumber sebelum masuk laporan."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-id-experience-3",
          fields: {
            title: plain("Data Analyst"),
            company: plain("Bank Mitra Nusa"),
            location: plain("Bandung, Indonesia"),
            companyContext: plain(""),
            website: plain("bankmitranusa.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("Menganalisis perilaku "),
                  b("150 ribu"),
                  t(
                    " nasabah tabungan untuk menyusun segmentasi yang dipakai tim pemasaran.",
                  ),
                ),
                li(
                  t(
                    "Mengotomatiskan laporan bulanan dengan SQL dan Python, menghemat sekitar ",
                  ),
                  b("16 jam"),
                  t(" kerja per bulan."),
                ),
                li(
                  t(
                    "Membersihkan dan menggabungkan data dari tiga sistem inti dengan tingkat kecocokan ",
                  ),
                  b("96%"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-id-projects",
      type: "projects",
      title: "Proyek",
      entries: [
        {
          id: "persona-technology-id-projects-1",
          fields: {
            title: plain("harga-pangan-id"),
            company: plain("Pembuat dan maintainer"),
            website: plain("github.com/dewianggraini/harga-pangan-id"),
            startDate: plain("2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Dataset terbuka dan model prakiraan harga pangan harian untuk ",
                  ),
                  b("34"),
                  t(" provinsi."),
                ),
                li(
                  t("Dipakai oleh "),
                  b("3"),
                  t(" kelompok riset dan satu komunitas jurnalis data."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-id-projects-2",
          fields: {
            title: plain("Kompetisi Data Science Indonesia"),
            company: plain("Peringkat 3 nasional"),
            website: plain("kaggle.com/dewianggraini"),
            startDate: plain("2020"),
            endDate: plain("2020"),
            description: prose(
              ul(
                li(
                  t("Meraih peringkat "),
                  b("3 dari 420"),
                  t(
                    " tim dengan ensambel model dan validasi silang yang cermat.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-id-education",
      type: "education",
      title: "Pendidikan",
      entries: [
        {
          id: "persona-technology-id-education-1",
          fields: {
            institution: plain("Institut Teknologi Nusantara"),
            degree: plain("S2 Ilmu Komputer"),
            location: plain("Bandung, Indonesia"),
            startDate: plain("2015"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "IPK 3,85. Tesis tentang pembelajaran mesin untuk prakiraan data deret waktu yang jarang. Asisten dosen mata kuliah statistika.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-id-education-2",
          fields: {
            institution: plain("Universitas Cendana Raya"),
            degree: plain("S1 Statistika"),
            location: plain("Yogyakarta, Indonesia"),
            startDate: plain("2011"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Lulus cum laude (IPK 3,72). Ketua divisi data di himpunan mahasiswa statistika.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-id-certifications",
      type: "certifications",
      title: "Sertifikat",
      entries: [
        {
          id: "persona-technology-id-certifications-1",
          fields: {
            name: plain("TensorFlow Developer Certificate"),
            issuer: plain("Program Sertifikasi TensorFlow"),
            url: plain("tensorflow.example.com/certificate"),
          },
        },
        {
          id: "persona-technology-id-certifications-2",
          fields: {
            name: plain("Sertifikasi Profesi Data Scientist"),
            issuer: plain("Badan Nasional Sertifikasi Profesi"),
            url: plain("bnsp.example.com/verifikasi"),
          },
        },
      ],
    },
    {
      id: "persona-technology-id-publications",
      type: "custom",
      variant: "list",
      title: "Publikasi dan Presentasi",
      entries: [
        {
          id: "persona-technology-id-publications-1",
          fields: {
            title: plain("Prakiraan Harga Pangan dengan Model Hibrida"),
            subtitle: plain("Konferensi Sains Data Indonesia"),
            startDate: plain("Nov 2023"),
            endDate: plain("Nov 2023"),
            description: prose(
              p(
                t(
                  "Makalah tentang model hibrida deret waktu dengan galat turun ",
                ),
                b("19%"),
                t(" dibanding model dasar."),
              ),
            ),
          },
        },
        {
          id: "persona-technology-id-publications-2",
          fields: {
            title: plain("Pengujian A/B di Marketplace"),
            subtitle: plain("Komunitas Data Bandung"),
            startDate: plain("May 2022"),
            endDate: plain("May 2022"),
            description: prose(
              p(
                t("Presentasi untuk "),
                b("180"),
                t(" peserta tentang desain eksperimen dan jebakan yang umum."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-id-skills",
      type: "skills",
      title: "Keahlian",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-id-skills-1",
          fields: {
            name: plain("Python (pandas, scikit-learn, PyTorch)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-id-skills-2",
          fields: { name: plain("SQL"), level: plain("Expert") },
        },
        {
          id: "persona-technology-id-skills-3",
          fields: {
            name: plain("Machine learning terapan"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-id-skills-4",
          fields: { name: plain("Pengujian A/B"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-id-skills-5",
          fields: {
            name: plain("Prakiraan deret waktu"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-id-skills-6",
          fields: {
            name: plain("XGBoost dan LightGBM"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-id-skills-7",
          fields: { name: plain("Airflow dan dbt"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-id-skills-8",
          fields: {
            name: plain("Metabase dan Looker Studio"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-id-skills-9",
          fields: { name: plain("Spark"), level: plain("Intermediate") },
        },
        {
          id: "persona-technology-id-skills-10",
          fields: { name: plain("MLflow"), level: plain("Intermediate") },
        },
      ],
    },
    {
      id: "persona-technology-id-languages",
      type: "languages",
      title: "Bahasa",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-id-languages-1",
          fields: { name: plain("Bahasa Indonesia"), level: plain("Native") },
        },
        {
          id: "persona-technology-id-languages-2",
          fields: {
            name: plain("Bahasa Inggris"),
            level: plain("Professional"),
          },
        },
        {
          id: "persona-technology-id-languages-3",
          fields: { name: plain("Bahasa Sunda"), level: plain("Professional") },
        },
      ],
    },
  ],
};
