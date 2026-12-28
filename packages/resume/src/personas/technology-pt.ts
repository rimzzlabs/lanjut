import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Persona em português do Brasil: Rafael Souza, cientista de dados (Belo Horizonte). */
export const PERSONA_TECHNOLOGY_PT: Resume = {
  id: "persona-technology-pt",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "pt",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Rafael"),
      lastName: plain("Souza"),
      jobTitle: plain("Cientista de dados"),
      email: plain("rafael.souza@example.com"),
      phone: plain("+5531912345678"),
      city: plain("Belo Horizonte"),
      province: plain("MG"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "persona-technology-pt-link-github",
        platform: "github",
        url: "github.com/rsouza",
      },
      {
        id: "persona-technology-pt-link-kaggle",
        platform: "kaggle",
        url: "kaggle.com/rsouza",
      },
      {
        id: "persona-technology-pt-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/rafaelsouza",
      },
    ],
  },
  sections: [
    {
      id: "persona-technology-pt-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "persona-technology-pt-summary-1",
          fields: {
            body: prose(
              p(
                t("Cientista de dados com "),
                b("mais de 7 anos"),
                t(
                  " de experiência transformando dados bagunçados de produto e transações em modelos que vão para produção. Forte em ",
                ),
                b("Python"),
                t(", "),
                b("SQL"),
                t(" e "),
                i("inferência causal"),
                t(
                  ", com histórico em sistemas de previsão e ranqueamento que aumentaram receita e retenção. Habituado a assumir um projeto da primeira consulta ao monitoramento em produção.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-pt-experience",
      type: "experience",
      title: "Experiência",
      entries: [
        {
          id: "persona-technology-pt-experience-1",
          fields: {
            title: plain("Cientista de dados sênior"),
            company: plain("Analítica Mantiqueira"),
            location: plain("Belo Horizonte, MG"),
            companyContext: plain(
              "Plataforma de analytics para varejo com 600 lojas",
            ),
            website: plain("analiticamantiqueira.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Criação de um modelo de previsão de demanda com gradient boosting, que reduziu as rupturas de estoque em ",
                  ),
                  b("18 %"),
                  t(" em "),
                  b("600"),
                  t(" lojas."),
                ),
                li(
                  t(
                    "Construção de um framework de experimentos com redução de variância CUPED, que encurtou a duração média dos testes de 21 para ",
                  ),
                  b("12 dias"),
                  t("."),
                ),
                li(
                  t(
                    "Migração de um job noturno em lote para um pipeline de streaming, com queda da latência de previsão de 6 horas para ",
                  ),
                  b("4 minutos"),
                  t("."),
                ),
                li(
                  t("Publicação do toolkit open source "),
                  link(
                    "mantiqueira-forecast",
                    "https://github.com/rsouza/previsao-demanda",
                  ),
                  t(", adotado por "),
                  b("5"),
                  t(" equipes internas."),
                ),
                li(
                  t("Mentoria de "),
                  b("3"),
                  t(
                    " analistas e definição do checklist da equipe para features, vazamento de dados e model cards.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-pt-experience-2",
          fields: {
            title: plain("Cientista de dados"),
            company: plain("Grupo Varejo Paulista"),
            location: plain("São Paulo, SP"),
            companyContext: plain(""),
            website: plain("grupovarejopaulista.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Treinamento de um modelo de churn com "),
                  b("2,4 milhões"),
                  t(
                    " de contas de fidelidade, que elevou a resposta às campanhas em ",
                  ),
                  b("22 %"),
                  t(" e economizou "),
                  b("R$ 1,1 milhão"),
                  t(" por ano em ofertas."),
                ),
                li(
                  t(
                    "Criação de um modelo de ranqueamento de produtos para a loja virtual, que aumentou a taxa de adição ao carrinho em ",
                  ),
                  b("9 %"),
                  t(" em um teste A/B."),
                ),
                li(
                  t(
                    "Automação do relatório semanal para a diretoria com dbt e SQL, com economia de cerca de ",
                  ),
                  b("10 horas"),
                  t(" por semana para os analistas."),
                ),
                li(
                  t("Criação de verificações de "),
                  i("qualidade de dados"),
                  t(" que detectaram "),
                  b("14"),
                  t(
                    " quebras de esquema nos sistemas de origem antes de chegarem aos dashboards.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-pt-experience-3",
          fields: {
            title: plain("Analista de dados"),
            company: plain("Saúde Planalto"),
            location: plain("Curitiba, PR"),
            companyContext: plain(""),
            website: plain("saudeplanalto.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t(
                    "Modelagem do risco de falta de pacientes com regressão logística, com redução de ",
                  ),
                  b("11 %"),
                  t(" nas consultas perdidas das clínicas."),
                ),
                li(
                  t("Construção de dashboards no Tableau para "),
                  b("40"),
                  t(" gestores de clínicas e substituição de "),
                  b("30"),
                  t(" planilhas manuais."),
                ),
                li(
                  t(
                    "Limpeza e cruzamento de dados de faturamento de três sistemas, com taxa de correspondência de ",
                  ),
                  b("97 %"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-pt-projects",
      type: "projects",
      title: "Projetos",
      entries: [
        {
          id: "persona-technology-pt-projects-1",
          fields: {
            title: plain("isar-forecast"),
            company: plain("Criador e mantenedor"),
            website: plain("github.com/rsouza/previsao-demanda"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Toolkit open source para previsão hierárquica de séries temporais com ",
                  ),
                  b("mais de 900"),
                  t(" estrelas no GitHub."),
                ),
                li(
                  t(
                    "Inclui backtesting, intervalos de previsão e uma CLI pequena para execuções agendadas.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-pt-projects-2",
          fields: {
            title: plain("Kaggle Tabular Playground"),
            company: plain("Medalha de ouro, top 1 %"),
            website: plain("kaggle.com/rsouza"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Posição "),
                  b("12 de 1.900"),
                  t(
                    " equipes, com um ensemble empilhado e validação cruzada cuidadosa.",
                  ),
                ),
                li(
                  t("Notebook sobre seleção de features com mais de "),
                  b("3.000"),
                  t(" upvotes."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-pt-education",
      type: "education",
      title: "Formação",
      entries: [
        {
          id: "persona-technology-pt-education-1",
          fields: {
            institution: plain("Universidade Federal de Minas Gerais"),
            degree: plain("Mestrado em Estatística"),
            location: plain("Belo Horizonte, MG"),
            startDate: plain("2015"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Média 9,2. Dissertação sobre modelos bayesianos hierárquicos para dados esparsos de vendas. Monitor de regressão aplicada.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-pt-education-2",
          fields: {
            institution: plain("Universidade Federal de Minas Gerais"),
            degree: plain("Bacharelado em Matemática"),
            location: plain("Belo Horizonte, MG"),
            startDate: plain("2011"),
            endDate: plain("2015"),
            details: prose(
              p(t("Ênfase em ciência da computação. Graduação com honras.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-pt-certifications",
      type: "certifications",
      title: "Certificações",
      entries: [
        {
          id: "persona-technology-pt-certifications-1",
          fields: {
            name: plain("TensorFlow Developer Certificate"),
            issuer: plain("TensorFlow Certificate Program"),
            url: plain("tensorflow.example.com/certificate"),
          },
        },
        {
          id: "persona-technology-pt-certifications-2",
          fields: {
            name: plain("Professional Data Engineer"),
            issuer: plain("Cloud Skills Institute"),
            url: plain("cloudskills.example.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-technology-pt-publications",
      type: "custom",
      variant: "list",
      title: "Publicações e palestras",
      entries: [
        {
          id: "persona-technology-pt-publications-1",
          fields: {
            title: plain("Redução de variância em testes A/B no varejo"),
            subtitle: plain("Congresso de Estatística Aplicada"),
            startDate: plain("Oct 2023"),
            endDate: plain("Oct 2023"),
            description: prose(
              p(
                t("Palestra sobre "),
                b("CUPED"),
                t(" na prática, com um exemplo real de "),
                b("600"),
                t(" lojas."),
              ),
            ),
          },
        },
        {
          id: "persona-technology-pt-publications-2",
          fields: {
            title: plain("Previsões hierárquicas em larga escala"),
            subtitle: plain("Meetup de Ciência de Dados BH"),
            startDate: plain("Mar 2022"),
            endDate: plain("Mar 2022"),
            description: prose(
              p(
                t("Palestra convidada para "),
                b("250"),
                t(
                  " participantes sobre a reconciliação de previsões entre loja e região.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-pt-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-pt-skills-1",
          fields: {
            name: plain("Python (pandas, scikit-learn, PyTorch)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-pt-skills-2",
          fields: { name: plain("SQL"), level: plain("Expert") },
        },
        {
          id: "persona-technology-pt-skills-3",
          fields: {
            name: plain("Planejamento de experimentos e inferência causal"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-pt-skills-4",
          fields: {
            name: plain("Previsão de séries temporais"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-pt-skills-5",
          fields: {
            name: plain("XGBoost e LightGBM"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-pt-skills-6",
          fields: { name: plain("dbt e Airflow"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-pt-skills-7",
          fields: {
            name: plain("Tableau e Looker"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-pt-skills-8",
          fields: { name: plain("Spark"), level: plain("Intermediate") },
        },
        {
          id: "persona-technology-pt-skills-9",
          fields: {
            name: plain("MLflow e monitoramento de modelos"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-technology-pt-skills-10",
          fields: { name: plain("R"), level: plain("Intermediate") },
        },
      ],
    },
    {
      id: "persona-technology-pt-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-pt-languages-1",
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "persona-technology-pt-languages-2",
          fields: { name: plain("Inglês"), level: plain("Professional") },
        },
        {
          id: "persona-technology-pt-languages-3",
          fields: { name: plain("Espanhol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
