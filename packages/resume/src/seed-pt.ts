import { b, i, li, link, p, plain, prose, t, ul } from "./seed-runs";
import type { Resume } from "./types";
import { CURRENT_SCHEMA_VERSION } from "./types";

/** O exemplo em português do Brasil, o mesmo currículo de `SEED_RESUME`. Datas e níveis ficam na forma em inglês: o idioma do documento os traduz ao renderizar. */
export const SEED_RESUME_PT: Resume = {
  id: "seed",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled résumé",
  templateId: "awal",
  language: "pt",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Mariana"),
      lastName: plain("Costa"),
      jobTitle: plain("Engenheira de software"),
      email: plain("mariana.costa@example.com"),
      phone: plain("+5511912345678"),
      city: plain("São Paulo"),
      province: plain("SP"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "seed-link-website",
        platform: "website",
        url: "marianacosta.dev",
      },
      {
        id: "seed-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/marianacosta",
      },
      {
        id: "seed-link-github",
        platform: "github",
        url: "github.com/marianacosta",
      },
    ],
  },
  sections: [
    {
      id: "seed-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "seed-summary-1",
          fields: {
            body: prose(
              p(
                t("Engenheira de software com "),
                b("mais de 8 anos"),
                t(
                  " de experiência no desenvolvimento de serviços web e aplicações confiáveis para fintechs e SaaS. Sólida experiência em ",
                ),
                b("TypeScript"),
                t(", "),
                b("Go"),
                t(" e PostgreSQL, com foco em "),
                i("confiabilidade de sistemas"),
                t(
                  " e em resultados mensuráveis. Habituada a conduzir projetos da ideia à operação e a orientar equipes.",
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
      title: "Experiência",
      entries: [
        {
          id: "seed-experience-1",
          fields: {
            title: plain("Engenheira de software sênior"),
            company: plain("Acme Corp"),
            location: plain("São Paulo, SP"),
            companyContext: plain(
              "Plataforma de pagamentos B2B para 2 milhões de lojistas",
            ),
            website: plain("acme.example.com"),
            startDate: plain("Mar 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Migração de um monólito de 200.000 linhas de código para serviços tipados, com redução de ",
                  ),
                  b("40 %"),
                  t(" nos incidentes em produção."),
                ),
                li(
                  t(
                    "Desenho do pipeline de conciliação de pagamentos, com precisão de ",
                  ),
                  b("99,99 %"),
                  t(" em cada ciclo de liquidação."),
                ),
                li(
                  t("Redução de "),
                  b("55 %"),
                  t(
                    " na latência p95 da API com ajuste de consultas e cache, de 480 ms para ",
                  ),
                  b("210 ms"),
                  t("."),
                ),
                li(
                  t(
                    "Criação de um serviço de eventos em tempo real com Kafka, que alimenta dashboards para ",
                  ),
                  b("12.000"),
                  t(" usuários ativos por semana."),
                ),
                li(
                  t("Manutenção do "),
                  link("pg-jobs", "https://github.com/marianacosta/pg-jobs"),
                  t(", uma fila de jobs open source para PostgreSQL com "),
                  b("mais de 2.000 estrelas"),
                  t("."),
                ),
                li(
                  t(
                    "Mentoria de quatro engenheiros e definição dos padrões da equipe para code review, testes e deploys.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-2",
          fields: {
            title: plain("Engenheira de software"),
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
                    "Criação da API de relatórios por trás do dashboard de análises dos clientes, usada por ",
                  ),
                  b("12.000"),
                  t(" usuários ativos por semana."),
                ),
                li(
                  t(
                    "Introdução de pipelines de CI e modelos de serviço compartilhados, com entregas de funcionalidades cerca de ",
                  ),
                  b("30 %"),
                  t(" mais rápidas."),
                ),
                li(
                  t(
                    "Adoção de feature flags e testes A/B (GrowthBook), de modo que toda mudança fosse liberada de forma gradual e medida.",
                  ),
                ),
                li(
                  t("Aumento da disponibilidade dos serviços centrais para "),
                  b("99,95 %"),
                  t(
                    " com health checks, novas tentativas e manuais de plantão.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-3",
          fields: {
            title: plain("Desenvolvedora de software júnior"),
            company: plain("Initech"),
            location: plain("Curitiba, PR"),
            companyContext: plain(""),
            website: plain("initech.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("Jun 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Criação de ferramentas internas e APIs REST em Node.js e PostgreSQL para grandes clientes.",
                  ),
                ),
                li(
                  t("Automação dos testes de regressão, com redução de "),
                  b("20 %"),
                  t(" no tempo de testes manuais."),
                ),
                li(
                  t(
                    "Publicação de uma biblioteca de validação de dados, ainda usada em três aplicações internas.",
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
      title: "Estágios",
      entries: [
        {
          id: "seed-internship-1",
          fields: {
            title: plain("Estagiária de engenharia de software"),
            company: plain("Hooli"),
            location: plain("Campinas, SP"),
            companyContext: plain(
              "Empresa de tecnologia de consumo com produtos conectados",
            ),
            website: plain("hooli.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Criação de uma API de configurações de dispositivos em "),
                  b("Go"),
                  t(", usada por todo o grupo beta até o fim do verão."),
                ),
                li(
                  t(
                    "Escrita dos primeiros testes de integração da equipe, com cobertura de ",
                  ),
                  b("70 %"),
                  t(" no pacote de API compartilhado."),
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
      title: "Projetos",
      entries: [
        {
          id: "seed-projects-1",
          fields: {
            title: plain("pg-jobs"),
            company: plain("Criadora e mantenedora"),
            website: plain("github.com/marianacosta/pg-jobs"),
            startDate: plain("2020"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Fila de jobs open source para Node.js sobre PostgreSQL com ",
                  ),
                  b("mais de 2.000 estrelas"),
                  t(" e mais de 40 colaboradores."),
                ),
                li(
                  t(
                    "Executa tarefas em segundo plano em produção em várias equipes de pagamentos e SaaS.",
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
      title: "Organizações",
      entries: [
        {
          id: "seed-organizations-1",
          fields: {
            role: plain("Organizadora"),
            organization: plain("Meetup de Backend de São Paulo"),
            startDate: plain("Jan 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Curadoria de palestras mensais para uma comunidade de "),
                  b("1.800 membros"),
                  t(" e coordenação de palestrantes, locais e patrocinadores."),
                ),
                li(
                  t(
                    "Criação de um formato de lightning talks que deu palco a mais de 30 palestrantes de primeira viagem.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-organizations-2",
          fields: {
            role: plain("Presidente"),
            organization: plain("Clube de Programação, USP"),
            startDate: plain("2016"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("Crescimento do clube de 30 para "),
                  b("120 membros"),
                  t(" e oficinas práticas semanais."),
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
      title: "Formação",
      entries: [
        {
          id: "seed-education-1",
          fields: {
            institution: plain("Universidade de São Paulo"),
            degree: plain("Bacharelado em Ciência da Computação"),
            location: plain("São Paulo, SP"),
            startDate: plain("2014"),
            endDate: plain("2018"),
            details: prose(
              p(
                t(
                  "Graduação com honras (média 8,8). Disciplinas em interação humano-computador, sistemas distribuídos e algoritmos. Presidente do clube de desenvolvimento web do campus.",
                ),
              ),
            ),
          },
        },
        {
          id: "seed-education-2",
          fields: {
            institution: plain("Recurse Center"),
            degree: plain("Residência em engenharia de software"),
            location: plain("New York, NY"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Residência autodirigida com foco em programação de sistemas, compiladores e contribuições open source.",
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
      title: "Certificações",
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
            name: plain("APIs GraphQL e REST"),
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
            name: plain("Testes (Playwright, Vitest)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-8",
          fields: {
            name: plain("Kafka e streaming de eventos"),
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
            name: plain("CI/CD e Docker"),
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
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "seed-languages-2",
          fields: { name: plain("Inglês"), level: plain("Professional") },
        },
        {
          id: "seed-languages-3",
          fields: {
            name: plain("Espanhol"),
            level: plain("Conversational"),
          },
        },
      ],
    },
  ],
};
