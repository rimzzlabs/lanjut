import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Persona en español: Sofía Herrera, analista financiera sénior (FP&A) en Bogotá. */
export const PERSONA_BUSINESS_ES: Resume = {
  id: "persona-business-es",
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
      firstName: plain("Sofía"),
      lastName: plain("Herrera"),
      jobTitle: plain("Analista financiera sénior"),
      email: plain("sofia.herrera@example.com"),
      phone: plain("+573012345148"),
      city: plain("Bogotá"),
      province: plain("Cundinamarca"),
      country: plain("Colombia"),
    },
    links: [
      {
        id: "persona-business-es-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/sofiaherrera",
      },
      {
        id: "persona-business-es-link-website",
        platform: "website",
        url: "sofiaherrera.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-business-es-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "persona-business-es-summary-1",
          fields: {
            body: prose(
              p(
                t("Analista financiera con "),
                b("9 años"),
                t(
                  " de experiencia en FP&A y finanzas corporativas en consumo masivo y logística. Elabora ",
                ),
                i("pronósticos basados en drivers"),
                t(
                  ", presupuestos e informes para la junta directiva que los líderes usan para decidir. Dirigió la planificación de un negocio con ",
                ),
                b("420 millones de dólares"),
                t(
                  " en ingresos y redujo el ciclo mensual del pronóstico de 9 a 4 días. Charterholder CFA, con gran dominio de Excel, SQL y Power BI.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-es-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "persona-business-es-experience-1",
          fields: {
            title: plain("Analista financiera sénior, FP&A"),
            company: plain("Aguaclara Alimentos"),
            location: plain("Bogotá, Colombia"),
            companyContext: plain(
              "Fabricante de alimentos empacados con 420 millones de dólares en ingresos anuales",
            ),
            website: plain("aguaclara.example.com"),
            startDate: plain("Apr 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Responsable del presupuesto anual y del "),
                  b("plan a 3 años"),
                  t(" de la división de snacks, con "),
                  b("420 millones de dólares"),
                  t(" en ingresos y 14 centros de costo."),
                ),
                li(
                  t(
                    "Rediseñé el pronóstico móvil como un modelo basado en drivers y subí la precisión del 88 % al ",
                  ),
                  b("96 %"),
                  t(" en dos trimestres."),
                ),
                li(
                  t("Identifiqué "),
                  b("6,8 millones de dólares"),
                  t(
                    " de ahorro en gasto comercial con un análisis del retorno de las promociones, adoptado por los líderes de ventas y mercadeo.",
                  ),
                ),
                li(
                  t("Reduje el ciclo mensual del pronóstico de 9 días a "),
                  b("4 días"),
                  t(
                    " al automatizar la extracción de datos con SQL y Power BI.",
                  ),
                ),
                li(
                  t(
                    "Presento los resultados trimestrales al CFO y a la junta directiva, y oriento a dos analistas junior.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-es-experience-2",
          fields: {
            title: plain("Analista financiera"),
            company: plain("Logística Andina"),
            location: plain("Medellín, Colombia"),
            companyContext: plain(
              "Transportista regional de carga con 1.200 camiones",
            ),
            website: plain("logisticaandina.example.com"),
            startDate: plain("Aug 2018"),
            endDate: plain("Mar 2021"),
            description: prose(
              ul(
                li(
                  t("Modelé la rentabilidad de "),
                  b("220"),
                  t(
                    " rutas de carga y ajusté las tarifas de las 30 más débiles, con lo que sumé ",
                  ),
                  b("3,1 millones de dólares"),
                  t(" de margen."),
                ),
                li(
                  t(
                    "Elaboré el plan de capital para la renovación de la flota por ",
                  ),
                  b("45 millones de dólares"),
                  t(
                    ", con escenarios de leasing frente a compra revisados por el CFO.",
                  ),
                ),
                li(
                  t(
                    "Reduje la variación entre el presupuesto y el costo real de combustible del 11 % al ",
                  ),
                  b("4 %"),
                  t(" con un tablero semanal de coberturas."),
                ),
                li(
                  t("Apoyé el "),
                  link(
                    "estudio de electrificación de la flota",
                    "https://example.com/logistica-andina-ev",
                  ),
                  t(" con un modelo de costo total de propiedad."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-es-experience-3",
          fields: {
            title: plain("Contadora"),
            company: plain("Cordillera Capital Partners"),
            location: plain("Bogotá, Colombia"),
            companyContext: plain(""),
            website: plain("cordillera.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t("Cerré mensualmente los libros de "),
                  b("12"),
                  t(
                    " empresas del portafolio y concilié los saldos intercompañía hasta dejarlos en cero.",
                  ),
                ),
                li(
                  t("Automaticé el libro de consolidación y ahorré "),
                  b("15 horas"),
                  t(" por cierre."),
                ),
                li(
                  t("Apoyé dos auditorías externas sin hallazgos materiales."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-es-internship",
      type: "internship",
      title: "Prácticas",
      entries: [
        {
          id: "persona-business-es-internship-1",
          fields: {
            title: plain("Practicante de verano en finanzas"),
            company: plain("Banco Piedra Roja"),
            location: plain("Cali, Colombia"),
            companyContext: plain("Banco minorista regional"),
            website: plain("piedraroja.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Analicé "),
                  b("1.500"),
                  t(
                    " expedientes de crédito de pequeñas empresas y señalé 40 con datos de covenants incompletos.",
                  ),
                ),
                li(
                  t("Elaboré un pronóstico de depósitos a "),
                  b("12 meses"),
                  t(
                    " que el equipo de la sucursal usó para planificar la liquidez.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-es-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "persona-business-es-education-1",
          fields: {
            institution: plain("Universidad de los Andes"),
            degree: plain("MBA, Finanzas corporativas (tiempo parcial)"),
            location: plain("Bogotá, Colombia"),
            startDate: plain("2019"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "Graduada con distinción. Cursos de valoración, estructura de capital y modelación financiera. Finalista en el concurso nacional de casos.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-es-education-2",
          fields: {
            institution: plain("Pontificia Universidad Javeriana"),
            degree: plain("Profesional en Finanzas"),
            location: plain("Bogotá, Colombia"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "Promedio 4,6 sobre 5. Cuadro de honor durante seis semestres. Tesorera del Club de Inversión, que gestionó un fondo estudiantil de ",
                ),
                b("80.000 dólares"),
                t("."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-es-certifications",
      type: "certifications",
      title: "Certificaciones",
      entries: [
        {
          id: "persona-business-es-certifications-1",
          fields: {
            name: plain("Chartered Financial Analyst (CFA)"),
            issuer: plain("CFA Institute"),
            url: plain("cfainstitute.org/verify"),
          },
        },
        {
          id: "persona-business-es-certifications-2",
          fields: {
            name: plain("Financial Modeling & Valuation Analyst (FMVA)"),
            issuer: plain("Corporate Finance Institute"),
            url: plain("corporatefinanceinstitute.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-business-es-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-es-skills-1",
          fields: {
            name: plain("Modelación financiera"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-es-skills-2",
          fields: {
            name: plain("Presupuesto y pronósticos"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-es-skills-3",
          fields: {
            name: plain("Excel (Power Query, VBA)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-es-skills-4",
          fields: {
            name: plain("Análisis de variaciones"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-business-es-skills-5",
          fields: { name: plain("SQL"), level: plain("Advanced") },
        },
        {
          id: "persona-business-es-skills-6",
          fields: { name: plain("Power BI"), level: plain("Advanced") },
        },
        {
          id: "persona-business-es-skills-7",
          fields: {
            name: plain("SAP y Oracle EPM"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-business-es-skills-8",
          fields: {
            name: plain("Valoración (DCF, comparables)"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-business-es-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-es-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "persona-business-es-languages-2",
          fields: { name: plain("Inglés"), level: plain("Professional") },
        },
        {
          id: "persona-business-es-languages-3",
          fields: { name: plain("Portugués"), level: plain("Basic") },
        },
      ],
    },
  ],
};
