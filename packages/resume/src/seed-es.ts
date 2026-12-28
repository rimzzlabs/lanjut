import { b, i, li, link, p, plain, prose, t, ul } from "./seed-runs";
import type { Resume } from "./types";
import { CURRENT_SCHEMA_VERSION } from "./types";

/**
 * La muestra en español, el mismo currículum que `SEED_RESUME` en español. Las fechas y
 * los niveles conservan su forma almacenada en inglés: el idioma del documento
 * los traduce al renderizar.
 */
export const SEED_RESUME_ES: Resume = {
  id: "seed",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "es",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Lucía"),
      lastName: plain("Fernández"),
      jobTitle: plain("Ingeniera de software"),
      email: plain("lucia.fernandez@example.com"),
      phone: plain("+34612345678"),
      city: plain("Madrid"),
      province: plain("Comunidad de Madrid"),
      country: plain("España"),
    },
    links: [
      {
        id: "seed-link-website",
        platform: "website",
        url: "luciafernandez.dev",
      },
      {
        id: "seed-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/luciafernandez",
      },
      {
        id: "seed-link-github",
        platform: "github",
        url: "github.com/luciafernandez",
      },
    ],
  },
  sections: [
    {
      id: "seed-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "seed-summary-1",
          fields: {
            body: prose(
              p(
                t("Ingeniera de software con "),
                b("más de 8 años"),
                t(
                  " de experiencia en el desarrollo de servicios y aplicaciones web fiables para fintech y SaaS. Sólida experiencia en ",
                ),
                b("TypeScript"),
                t(", "),
                b("Go"),
                t(" y PostgreSQL, con foco en la "),
                i("fiabilidad de los sistemas"),
                t(
                  " y en resultados medibles. Cómoda liderando proyectos de principio a fin y mentorizando equipos.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "seed-experience-1",
          fields: {
            title: plain("Ingeniera de software sénior"),
            company: plain("Acme Corp"),
            location: plain("Madrid, España"),
            companyContext: plain(
              "Plataforma de pagos B2B para 2 millones de comercios",
            ),
            website: plain("acme.example.com"),
            startDate: plain("Mar 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Liderazgo de la migración de un monolito de 200.000 líneas a servicios tipados, con una reducción de las incidencias en producción del ",
                  ),
                  b("40%"),
                  t("."),
                ),
                li(
                  t(
                    "Diseño del pipeline de conciliación de pagos, con una precisión del ",
                  ),
                  b("99,99%"),
                  t(" en cada ciclo de liquidación."),
                ),
                li(
                  t("Reducción de la latencia p95 de la API en un "),
                  b("55%"),
                  t(
                    " mediante optimización de consultas y caché, de 480 ms a ",
                  ),
                  b("210 ms"),
                  t("."),
                ),
                li(
                  t(
                    "Desarrollo de un servicio de eventos en tiempo real sobre Kafka que alimenta paneles para ",
                  ),
                  b("12.000"),
                  t(" usuarios activos semanales."),
                ),
                li(
                  t("Mantenimiento de "),
                  link("pg-jobs", "https://github.com/luciafernandez/pg-jobs"),
                  t(
                    ", una cola de trabajos de código abierto para PostgreSQL con ",
                  ),
                  b("más de 2.000 estrellas"),
                  t("."),
                ),
                li(
                  t(
                    "Mentoría de cuatro ingenieros y definición de los estándares del equipo para revisión de código, pruebas y despliegues.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-2",
          fields: {
            title: plain("Ingeniera de software"),
            company: plain("Globex"),
            location: plain("Remoto"),
            companyContext: plain(""),
            website: plain("globex.example.com"),
            startDate: plain("Jul 2018"),
            endDate: plain("Feb 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Desarrollo de la API de reportes detrás del panel de analítica de clientes, utilizado por ",
                  ),
                  b("12.000"),
                  t(" usuarios activos semanales."),
                ),
                li(
                  t(
                    "Implantación de pipelines de CI y plantillas de servicios compartidas, con entregas de funcionalidades un ~",
                  ),
                  b("30%"),
                  t(" más rápidas."),
                ),
                li(
                  t(
                    "Incorporación de feature flags y pruebas A/B (GrowthBook) para que cada cambio se desplegara de forma gradual y medible.",
                  ),
                ),
                li(
                  t(
                    "Mejora de la disponibilidad de los servicios críticos hasta el ",
                  ),
                  b("99,95%"),
                  t(" con health checks, reintentos y guías de guardia."),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-3",
          fields: {
            title: plain("Desarrolladora de software junior"),
            company: plain("Initech"),
            location: plain("Barcelona, España"),
            companyContext: plain(""),
            website: plain("initech.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("Jun 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Desarrollo de herramientas internas y APIs REST en Node.js y PostgreSQL para grandes clientes.",
                  ),
                ),
                li(
                  t(
                    "Automatización de las pruebas de regresión, con una reducción del tiempo de pruebas manuales del ",
                  ),
                  b("20%"),
                  t("."),
                ),
                li(
                  t(
                    "Publicación de una librería de validación de datos que sigue en uso en tres aplicaciones internas.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-internship",
      type: "internship",
      title: "Prácticas",
      entries: [
        {
          id: "seed-internship-1",
          fields: {
            title: plain("Becaria de ingeniería de software"),
            company: plain("Hooli"),
            location: plain("Valencia, España"),
            companyContext: plain(
              "Empresa de tecnología de consumo que desarrolla productos conectados",
            ),
            website: plain("hooli.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Entrega de una API de ajustes de dispositivos en "),
                  b("Go"),
                  t(", usada por todo el grupo beta al terminar el verano."),
                ),
                li(
                  t(
                    "Redacción de las primeras pruebas de integración del equipo, con una cobertura del paquete de API compartido del ",
                  ),
                  b("70%"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-projects",
      type: "projects",
      title: "Proyectos",
      entries: [
        {
          id: "seed-projects-1",
          fields: {
            title: plain("pg-jobs"),
            company: plain("Creadora y mantenedora"),
            website: plain("github.com/luciafernandez/pg-jobs"),
            startDate: plain("2020"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Cola de trabajos de código abierto para Node.js sobre PostgreSQL con ",
                  ),
                  b("más de 2.000 estrellas"),
                  t(" y más de 40 colaboradores."),
                ),
                li(
                  t(
                    "Ejecuta tareas en segundo plano en producción en varios equipos de pagos y SaaS.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-organizations",
      type: "organizations",
      title: "Organizaciones",
      entries: [
        {
          id: "seed-organizations-1",
          fields: {
            role: plain("Organizadora"),
            organization: plain("Madrid Backend Engineers Meetup"),
            startDate: plain("Jan 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Organización de charlas mensuales para una comunidad de "),
                  b("1.800 miembros"),
                  t(" y coordinación de ponentes, espacios y patrocinadores."),
                ),
                li(
                  t(
                    "Creación de un formato de charlas relámpago que ha dado escenario a más de 30 ponentes primerizos.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-organizations-2",
          fields: {
            role: plain("Presidenta"),
            organization: plain(
              "Club de Programación, Universidad Politécnica de Madrid",
            ),
            startDate: plain("2016"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("Crecimiento del club de 30 a "),
                  b("120 miembros"),
                  t(" y talleres prácticos semanales."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "seed-education-1",
          fields: {
            institution: plain("Universidad Politécnica de Madrid"),
            degree: plain("Grado en Ingeniería Informática"),
            location: plain("Madrid, España"),
            startDate: plain("2014"),
            endDate: plain("2018"),
            details: prose(
              p(
                t(
                  "Graduada con honores (nota media 9,2 sobre 10). Asignaturas de interacción persona-ordenador, sistemas distribuidos y algoritmos. Presidenta del club de desarrollo web del campus.",
                ),
              ),
            ),
          },
        },
        {
          id: "seed-education-2",
          fields: {
            institution: plain("Recurse Center"),
            degree: plain("Residencia de desarrollo de software"),
            location: plain("Nueva York, NY"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Residencia autodirigida centrada en programación de sistemas, compiladores y contribuciones a código abierto.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-certifications",
      type: "certifications",
      title: "Certificaciones",
      entries: [
        {
          id: "seed-certifications-1",
          fields: {
            name: plain("AWS Certified Solutions Architect – Associate"),
            issuer: plain("Amazon Web Services"),
            url: plain("aws.amazon.com/verification"),
          },
        },
        {
          id: "seed-certifications-2",
          fields: {
            name: plain("Certified Kubernetes Application Developer (CKAD)"),
            issuer: plain("The Linux Foundation"),
            url: plain("training.linuxfoundation.org/certification/verify"),
          },
        },
        {
          id: "seed-certifications-3",
          fields: {
            name: plain("HashiCorp Certified: Terraform Associate"),
            issuer: plain("HashiCorp"),
            url: plain("hashicorp.com/certification"),
          },
        },
      ],
    },
    {
      id: "seed-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "seed-skills-1",
          fields: { name: plain("TypeScript"), level: plain("Expert") },
        },
        {
          id: "seed-skills-2",
          fields: { name: plain("Go"), level: plain("Expert") },
        },
        {
          id: "seed-skills-3",
          fields: { name: plain("PostgreSQL"), level: plain("Expert") },
        },
        {
          id: "seed-skills-4",
          fields: { name: plain("Node.js"), level: plain("Advanced") },
        },
        {
          id: "seed-skills-5",
          fields: {
            name: plain("APIs GraphQL y REST"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-6",
          fields: { name: plain("React"), level: plain("Advanced") },
        },
        {
          id: "seed-skills-7",
          fields: {
            name: plain("Pruebas (Playwright, Vitest)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-8",
          fields: {
            name: plain("Kafka y streaming de eventos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-9",
          fields: {
            name: plain("AWS (ECS, RDS, S3)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-10",
          fields: {
            name: plain("CI/CD y Docker"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "seed-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "seed-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "seed-languages-2",
          fields: { name: plain("Inglés"), level: plain("Professional") },
        },
        {
          id: "seed-languages-3",
          fields: { name: plain("Francés"), level: plain("Conversational") },
        },
      ],
    },
  ],
};
