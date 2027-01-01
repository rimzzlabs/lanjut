import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Currículum de ejemplo: Isabel Ortega, responsable de marketing digital (Valencia, España). */
export const PERSONA_MARKETING_ES: Resume = {
  id: "persona-marketing-es",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled résumé",
  templateId: "awal",
  language: "es",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Isabel"),
      lastName: plain("Ortega"),
      jobTitle: plain("Responsable de marketing digital"),
      email: plain("isabel.ortega@example.com"),
      phone: plain("+34612345678"),
      city: plain("Valencia"),
      province: plain("Valencia"),
      country: plain("España"),
    },
    links: [
      {
        id: "persona-marketing-es-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/isabelortega",
      },
      {
        id: "persona-marketing-es-link-website",
        platform: "website",
        url: "isabelortega.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-marketing-es-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "persona-marketing-es-summary-1",
          fields: {
            body: prose(
              p(
                t("Responsable de marketing digital con "),
                b("7 años"),
                t(
                  " de experiencia en crecimiento, contenido y publicidad de pago para marcas SaaS B2B y de comercio electrónico. Ha gestionado más de ",
                ),
                b("4,2 M€"),
                t(" de inversión publicitaria anual y ha construido "),
                i("programas de embudo completo"),
                t(
                  " que reducen el coste de adquisición mientras crece el pipeline. Trabaja codo con codo con ventas, producto y diseño para convertir los datos en campañas que salen a tiempo.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-es-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "persona-marketing-es-experience-1",
          fields: {
            title: plain("Responsable de marketing digital"),
            company: plain("Brisamar Software"),
            location: plain("Valencia, España"),
            companyContext: plain(
              "Software de flujos de trabajo para 6.000 equipos medianos",
            ),
            website: plain("brisamar.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Gestión de un presupuesto anual de pago de "),
                  b("2,8 M€"),
                  t(
                    " en Google Ads, LinkedIn y Meta Ads, con una reducción del coste por lead cualificado del ",
                  ),
                  b("34 %"),
                  t("."),
                ),
                li(
                  t(
                    "Rediseño del programa de correos de ciclo de vida en HubSpot, que elevó la conversión de prueba a pago del 9 % al ",
                  ),
                  b("14 %"),
                  t(" en dos trimestres."),
                ),
                li(
                  t(
                    "Dirección de un plan de SEO y contenido de 60 artículos que aumentó los registros orgánicos un ",
                  ),
                  b("120 %"),
                  t(" en 18 meses."),
                ),
                li(
                  t(
                    "Implantación de la atribución multitoque en Google Analytics 4 y Looker Studio, que reorientó ",
                  ),
                  b("600 k€"),
                  t(" de inversión hacia los mejores canales."),
                ),
                li(
                  t(
                    "Coordinación de un equipo de cuatro especialistas y dos freelances, con una revisión semanal de crecimiento con los responsables de ventas.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-es-experience-2",
          fields: {
            title: plain("Especialista en marketing de crecimiento"),
            company: plain("Costa Azahar Outdoor"),
            location: plain("Barcelona, España"),
            companyContext: plain(
              "Tienda en línea de material de montaña con 38 M€ en ventas",
            ),
            website: plain("costaazahar.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Gestión de búsqueda de pago y publicidad social de pago con un retorno de la inversión publicitaria combinado de ",
                  ),
                  b("4,6x"),
                  t("."),
                ),
                li(
                  t(
                    "Lanzamiento de un flujo de 12 correos de carrito abandonado que recuperó ",
                  ),
                  b("310 k€"),
                  t(" en ingresos el primer año."),
                ),
                li(
                  t("Realización de "),
                  b("45"),
                  t(
                    " pruebas A/B en páginas de destino, que subieron la conversión del sitio del 1,8 % al 2,7 %.",
                  ),
                ),
                li(
                  t("Crecimiento de la lista de correo de 40.000 a "),
                  b("110.000"),
                  t(" suscriptores con sorteos y un registro de fidelización."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-es-experience-3",
          fields: {
            title: plain("Coordinadora de marketing"),
            company: plain("Agencia Turia Media"),
            location: plain("Valencia, España"),
            companyContext: plain(""),
            website: plain("turiamedia.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t("Redacción y programación de contenido social para "),
                  b("12"),
                  t(
                    " clientes locales, con una tasa media de interacción del 5,2 %.",
                  ),
                ),
                li(
                  t(
                    "Elaboración de informes mensuales de rendimiento en Google Analytics que los clientes usaban para decidir su presupuesto.",
                  ),
                ),
                li(
                  t("Coordinación de 20 eventos y webinars con un total de "),
                  b("3.500"),
                  t(" inscripciones."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-es-projects",
      type: "projects",
      title: "Campañas",
      entries: [
        {
          id: "persona-marketing-es-projects-1",
          fields: {
            title: plain("Lanzamiento de primavera de Brisamar"),
            company: plain("Responsable de campaña"),
            website: plain("brisamar.example.com/lanzamiento"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              ul(
                li(
                  t(
                    "Planificación de un lanzamiento de seis semanas en canales de pago, correo y socios, con un presupuesto de ",
                  ),
                  b("450 k€"),
                  t("."),
                ),
                li(
                  t("Obtención de "),
                  b("2.100"),
                  t(" demos cualificadas, un "),
                  b("28 %"),
                  t(
                    " por encima del objetivo, con un coste por demo de 214 €.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-es-projects-2",
          fields: {
            title: plain("Rebajas de temporada de montaña"),
            company: plain("Responsable del canal de medios de pago"),
            website: plain("costaazahar.example.com/rebajas"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Gestión de 180 k€ de presupuesto de pago para alcanzar "),
                  b("1,4 M€"),
                  t(" en ventas en diez días."),
                ),
                li(
                  t("Publicación de la metodología completa en un "),
                  link(
                    "caso de estudio público",
                    "https://isabelortega.example.com/rebajas-de-temporada",
                  ),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-es-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "persona-marketing-es-education-1",
          fields: {
            institution: plain("Universitat de València"),
            degree: plain("Máster en Marketing Digital y Comunicación"),
            location: plain("Valencia, España"),
            startDate: plain("2016"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("Graduada con "),
                b("sobresaliente"),
                t(
                  ". Asignaturas de investigación de mercados, analítica web y estrategia de marca. Vicepresidenta de la asociación de estudiantes de marketing.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-es-education-2",
          fields: {
            institution: plain("Universitat de València"),
            degree: plain("Grado en Administración y Dirección de Empresas"),
            location: plain("Valencia, España"),
            startDate: plain("2013"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("Graduada con "),
                b("notable"),
                t(
                  ". Asignaturas de comportamiento del consumidor y analítica digital. Prácticas de diez semanas en comunicación local.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-es-certifications",
      type: "certifications",
      title: "Certificaciones",
      entries: [
        {
          id: "persona-marketing-es-certifications-1",
          fields: {
            name: plain("Google Ads Search Certification"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-es-certifications-2",
          fields: {
            name: plain("HubSpot Inbound Marketing Certification"),
            issuer: plain("HubSpot Academy"),
            url: plain("academy.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-es-certifications-3",
          fields: {
            name: plain("Certificación de Google Analytics"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/ga4"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-es-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-es-skills-1",
          fields: {
            name: plain("Medios de pago (Google Ads, Meta Ads, LinkedIn)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-es-skills-2",
          fields: {
            name: plain("SEO y estrategia de contenido"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-es-skills-3",
          fields: {
            name: plain("Google Analytics 4"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-es-skills-4",
          fields: {
            name: plain("HubSpot y email marketing"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-es-skills-5",
          fields: {
            name: plain("Pruebas A/B y optimización de conversión"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-es-skills-6",
          fields: {
            name: plain("Presupuestos y previsiones"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-es-skills-7",
          fields: {
            name: plain("Modelos de atribución"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-es-skills-8",
          fields: {
            name: plain("Paneles de Looker Studio"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-es-skills-9",
          fields: {
            name: plain("Liderazgo de equipos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-es-skills-10",
          fields: {
            name: plain("Redacción publicitaria"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-es-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-es-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "persona-marketing-es-languages-2",
          fields: { name: plain("Valenciano"), level: plain("Native") },
        },
        {
          id: "persona-marketing-es-languages-3",
          fields: { name: plain("Inglés"), level: plain("Professional") },
        },
      ],
    },
  ],
};
