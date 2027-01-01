import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Persona en español: Diego Ramírez, científico de datos (Ciudad de México). */
export const PERSONA_TECHNOLOGY_ES: Resume = {
  id: "persona-technology-es",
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
      firstName: plain("Diego"),
      lastName: plain("Ramírez"),
      jobTitle: plain("Científico de datos"),
      email: plain("diego.ramirez@example.com"),
      phone: plain("+525512345678"),
      city: plain("Ciudad de México"),
      province: plain("CDMX"),
      country: plain("México"),
    },
    links: [
      {
        id: "persona-technology-es-link-github",
        platform: "github",
        url: "github.com/dramirez",
      },
      {
        id: "persona-technology-es-link-kaggle",
        platform: "kaggle",
        url: "kaggle.com/dramirez",
      },
      {
        id: "persona-technology-es-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/diegoramirez",
      },
    ],
  },
  sections: [
    {
      id: "persona-technology-es-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "persona-technology-es-summary-1",
          fields: {
            body: prose(
              p(
                t("Científico de datos con "),
                b("más de 7 años"),
                t(
                  " de experiencia convirtiendo datos desordenados de producto y transacciones en modelos que llegan a producción. Sólido en ",
                ),
                b("Python"),
                t(", "),
                b("SQL"),
                t(" e "),
                i("inferencia causal"),
                t(
                  ", con trayectoria en sistemas de pronóstico y ranking que mejoraron ingresos y retención. Cómodo asumiendo un proyecto desde la primera consulta hasta el monitoreo en producción.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-es-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "persona-technology-es-experience-1",
          fields: {
            title: plain("Científico de datos sénior"),
            company: plain("Analítica Reforma"),
            location: plain("Ciudad de México, México"),
            companyContext: plain(
              "Plataforma de analítica para retail con 600 tiendas",
            ),
            website: plain("analiticareforma.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Desarrollo de un modelo de pronóstico de demanda con árboles de gradiente que redujo los quiebres de stock un ",
                  ),
                  b("18%"),
                  t(" en "),
                  b("600"),
                  t(" tiendas."),
                ),
                li(
                  t(
                    "Diseño de un marco de experimentación con reducción de varianza CUPED, que acortó la duración promedio de las pruebas de 21 días a ",
                  ),
                  b("12 días"),
                  t("."),
                ),
                li(
                  t(
                    "Migración de un proceso nocturno por lotes a un pipeline en streaming, reduciendo la latencia de predicción de 6 horas a ",
                  ),
                  b("4 minutos"),
                  t("."),
                ),
                li(
                  t("Publicación del kit de código abierto "),
                  link(
                    "reforma-forecast",
                    "https://github.com/dramirez/reforma-forecast",
                  ),
                  t(", adoptado por "),
                  b("5"),
                  t(" equipos internos."),
                ),
                li(
                  t("Mentoría de "),
                  b("3"),
                  t(
                    " analistas y definición de la lista de revisión del equipo para variables, fuga de datos y fichas de modelo.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-es-experience-2",
          fields: {
            title: plain("Científico de datos"),
            company: plain("Grupo Comercial Azteca"),
            location: plain("Monterrey, México"),
            companyContext: plain(""),
            website: plain("grupoazteca.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Entrenamiento de un modelo de fuga de clientes con "),
                  b("2,4 millones"),
                  t(
                    " de cuentas de lealtad, que elevó la respuesta a campañas un ",
                  ),
                  b("22%"),
                  t(" y ahorró "),
                  b("1,1 millones de pesos"),
                  t(" al año en ofertas."),
                ),
                li(
                  t(
                    "Creación de un modelo de ranking de productos para la tienda en línea que aumentó la tasa de añadido al carrito un ",
                  ),
                  b("9%"),
                  t(" en una prueba A/B."),
                ),
                li(
                  t(
                    "Automatización del reporte semanal para la dirección con dbt y SQL, con un ahorro de unas ",
                  ),
                  b("10 horas"),
                  t(" semanales a los analistas."),
                ),
                li(
                  t("Redacción de las validaciones de "),
                  i("calidad de datos"),
                  t(" que detectaron "),
                  b("14"),
                  t(
                    " cambios de esquema aguas arriba antes de llegar a los paneles.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-es-experience-3",
          fields: {
            title: plain("Analista de datos"),
            company: plain("Salud Bajío"),
            location: plain("Guadalajara, México"),
            companyContext: plain(""),
            website: plain("saludbajio.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t(
                    "Modelado del riesgo de inasistencia de pacientes con regresión logística, con una reducción de citas perdidas del ",
                  ),
                  b("11%"),
                  t(" en las clínicas."),
                ),
                li(
                  t("Creación de paneles en Tableau para "),
                  b("40"),
                  t(" gerentes de clínica y retiro de "),
                  b("30"),
                  t(" hojas de cálculo manuales."),
                ),
                li(
                  t(
                    "Limpieza y vinculación de datos de siniestros de tres sistemas, con una tasa de coincidencia del ",
                  ),
                  b("97%"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-es-projects",
      type: "projects",
      title: "Proyectos",
      entries: [
        {
          id: "persona-technology-es-projects-1",
          fields: {
            title: plain("reforma-forecast"),
            company: plain("Creador y mantenedor"),
            website: plain("github.com/dramirez/reforma-forecast"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Kit de código abierto para pronóstico de series de tiempo jerárquicas con ",
                  ),
                  b("más de 900"),
                  t(" estrellas en GitHub."),
                ),
                li(
                  t(
                    "Incluye backtesting, intervalos de predicción y una pequeña CLI para ejecuciones programadas.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-es-projects-2",
          fields: {
            title: plain("Kaggle Tabular Playground"),
            company: plain("Medalla de oro, top 1%"),
            website: plain("kaggle.com/dramirez"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Puesto "),
                  b("12 de 1.900"),
                  t(
                    " equipos con un ensamble apilado y una validación cruzada cuidadosa.",
                  ),
                ),
                li(
                  t("Cuaderno sobre selección de variables que reunió más de "),
                  b("3.000"),
                  t(" votos positivos."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-es-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "persona-technology-es-education-1",
          fields: {
            institution: plain("Universidad Nacional Autónoma de México"),
            degree: plain("Maestría en Ciencias, Estadística"),
            location: plain("Ciudad de México, México"),
            startDate: plain("2015"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Promedio 9,6 sobre 10. Tesis sobre modelos bayesianos jerárquicos para datos de ventas dispersos. Ayudante de la materia de regresión aplicada.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-es-education-2",
          fields: {
            institution: plain("Universidad Nacional Autónoma de México"),
            degree: plain("Licenciatura en Matemáticas"),
            location: plain("Ciudad de México, México"),
            startDate: plain("2011"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Especialidad secundaria en computación. Egresado con honores.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-es-certifications",
      type: "certifications",
      title: "Certificaciones",
      entries: [
        {
          id: "persona-technology-es-certifications-1",
          fields: {
            name: plain("TensorFlow Developer Certificate"),
            issuer: plain("Programa de certificación de TensorFlow"),
            url: plain("tensorflow.example.com/certificate"),
          },
        },
        {
          id: "persona-technology-es-certifications-2",
          fields: {
            name: plain("Ingeniero de datos profesional"),
            issuer: plain("Instituto de Habilidades en la Nube"),
            url: plain("cloudskills.example.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-technology-es-publications",
      type: "custom",
      variant: "list",
      title: "Publicaciones y charlas",
      entries: [
        {
          id: "persona-technology-es-publications-1",
          fields: {
            title: plain("Reducción de varianza en pruebas A/B de retail"),
            subtitle: plain("Congreso de Estadística Aplicada"),
            startDate: plain("Oct 2023"),
            endDate: plain("Oct 2023"),
            description: prose(
              p(
                t("Charla sobre "),
                b("CUPED"),
                t(" en la práctica, con un ejemplo real de "),
                b("600"),
                t(" tiendas."),
              ),
            ),
          },
        },
        {
          id: "persona-technology-es-publications-2",
          fields: {
            title: plain("Pronóstico de jerarquías a escala"),
            subtitle: plain("Meetup de Ciencia de Datos CDMX"),
            startDate: plain("Mar 2022"),
            endDate: plain("Mar 2022"),
            description: prose(
              p(
                t("Charla invitada ante "),
                b("250"),
                t(
                  " asistentes sobre la conciliación de pronósticos entre tienda y región.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-es-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-es-skills-1",
          fields: {
            name: plain("Python (pandas, scikit-learn, PyTorch)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-es-skills-2",
          fields: { name: plain("SQL"), level: plain("Expert") },
        },
        {
          id: "persona-technology-es-skills-3",
          fields: {
            name: plain("Diseño de experimentos e inferencia causal"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-es-skills-4",
          fields: {
            name: plain("Pronóstico de series de tiempo"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-es-skills-5",
          fields: {
            name: plain("XGBoost y LightGBM"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-es-skills-6",
          fields: { name: plain("dbt y Airflow"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-es-skills-7",
          fields: {
            name: plain("Tableau y Looker"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-es-skills-8",
          fields: { name: plain("Spark"), level: plain("Intermediate") },
        },
        {
          id: "persona-technology-es-skills-9",
          fields: {
            name: plain("MLflow y monitoreo de modelos"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-technology-es-skills-10",
          fields: { name: plain("R"), level: plain("Intermediate") },
        },
      ],
    },
    {
      id: "persona-technology-es-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-es-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "persona-technology-es-languages-2",
          fields: { name: plain("Inglés"), level: plain("Professional") },
        },
        {
          id: "persona-technology-es-languages-3",
          fields: { name: plain("Alemán"), level: plain("Basic") },
        },
      ],
    },
  ],
};
