import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemplo de marketing em português do Brasil: Larissa Ferreira, gerente de marketing digital em Florianópolis. */
export const PERSONA_MARKETING_PT: Resume = {
  id: "persona-marketing-pt",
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
      firstName: plain("Larissa"),
      lastName: plain("Ferreira"),
      jobTitle: plain("Gerente de marketing digital"),
      email: plain("larissa.ferreira@example.com"),
      phone: plain("+5548912345678"),
      city: plain("Florianópolis"),
      province: plain("SC"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "persona-marketing-pt-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/larissaferreira",
      },
      {
        id: "persona-marketing-pt-link-website",
        platform: "website",
        url: "larissaferreira.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-marketing-pt-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "persona-marketing-pt-summary-1",
          fields: {
            body: prose(
              p(
                t("Gerente de marketing digital com "),
                b("7 anos"),
                t(
                  " de experiência em crescimento, conteúdo e mídia paga para marcas de SaaS B2B e e-commerce. Já geriu mais de ",
                ),
                b("R$ 4,2 milhões"),
                t(" em investimento anual em anúncios e construiu "),
                i("programas de funil completo"),
                t(
                  " que reduzem o custo de aquisição enquanto o pipeline cresce. Trabalha de perto com vendas, produto e design para transformar dados em campanhas que vão ao ar no prazo.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-pt-experience",
      type: "experience",
      title: "Experiência",
      entries: [
        {
          id: "persona-marketing-pt-experience-1",
          fields: {
            title: plain("Gerente de marketing digital"),
            company: plain("Ondaclara Software"),
            location: plain("Florianópolis, SC"),
            companyContext: plain(
              "Software de fluxo de trabalho para 6.000 equipes de médio porte",
            ),
            website: plain("ondaclara.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Responsável por um orçamento anual de mídia paga de "),
                  b("R$ 2,8 milhões"),
                  t(" no Google Ads, LinkedIn e Meta Ads, com redução de "),
                  b("34 %"),
                  t(" no custo por lead qualificado."),
                ),
                li(
                  t(
                    "Reconstrução do programa de e-mails de ciclo de vida no HubSpot, que elevou a conversão de teste para plano pago de 9 % para ",
                  ),
                  b("14 %"),
                  t(" em dois trimestres."),
                ),
                li(
                  t(
                    "Liderança de um plano de SEO e conteúdo com 60 artigos, que aumentou os cadastros orgânicos em ",
                  ),
                  b("120 %"),
                  t(" em 18 meses."),
                ),
                li(
                  t(
                    "Implantação de atribuição multitoque no Google Analytics 4 e no Looker Studio, que realocou ",
                  ),
                  b("R$ 600 mil"),
                  t(" de investimento para os melhores canais."),
                ),
                li(
                  t(
                    "Gestão de uma equipe de quatro profissionais de marketing e dois freelancers, com reunião semanal de crescimento com a liderança de vendas.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-pt-experience-2",
          fields: {
            title: plain("Especialista em marketing de crescimento"),
            company: plain("Trilha Sul Outdoor"),
            location: plain("Curitiba, PR"),
            companyContext: plain(
              "Loja online de artigos de aventura com R$ 38 milhões em vendas",
            ),
            website: plain("trilhasuloutdoor.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Gestão de busca paga e mídia social paga, com retorno combinado sobre o investimento de ",
                  ),
                  b("4,6x"),
                  t("."),
                ),
                li(
                  t(
                    "Lançamento de um fluxo de 12 e-mails de carrinho abandonado que recuperou ",
                  ),
                  b("R$ 310 mil"),
                  t(" em receita no primeiro ano."),
                ),
                li(
                  t("Realização de "),
                  b("45"),
                  t(
                    " testes A/B em páginas de destino, que elevaram a conversão do site de 1,8 % para 2,7 %.",
                  ),
                ),
                li(
                  t("Crescimento da lista de e-mails de 40.000 para "),
                  b("110.000"),
                  t(" assinantes com sorteios e um cadastro de fidelidade."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-pt-experience-3",
          fields: {
            title: plain("Assistente de marketing"),
            company: plain("Agência Maré Digital"),
            location: plain("Florianópolis, SC"),
            companyContext: plain(""),
            website: plain("maredigital.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t("Redação e agendamento de conteúdo social para "),
                  b("12"),
                  t(
                    " clientes locais, com taxa média de engajamento de 5,2 %.",
                  ),
                ),
                li(
                  t(
                    "Criação de relatórios mensais de desempenho no Google Analytics que os clientes usavam para decidir o orçamento.",
                  ),
                ),
                li(
                  t("Coordenação de 20 eventos e webinários com um total de "),
                  b("3.500"),
                  t(" inscrições."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-pt-projects",
      type: "projects",
      title: "Campanhas",
      entries: [
        {
          id: "persona-marketing-pt-projects-1",
          fields: {
            title: plain("Lançamento de primavera Ondaclara"),
            company: plain("Líder da campanha"),
            website: plain("ondaclara.example.com/lancamento"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              ul(
                li(
                  t(
                    "Planejamento de um lançamento de seis semanas em canais pagos, e-mail e parceiros, com orçamento de ",
                  ),
                  b("R$ 450 mil"),
                  t("."),
                ),
                li(
                  t("Entrega de "),
                  b("2.100"),
                  t(" demonstrações qualificadas, "),
                  b("28 %"),
                  t(" acima da meta, com custo de R$ 214 por demonstração."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-pt-projects-2",
          fields: {
            title: plain("Liquidação da Temporada de Trilhas"),
            company: plain("Responsável por mídia paga"),
            website: plain("trilhasuloutdoor.example.com/liquidacao"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Gestão de R$ 180 mil em mídia paga e vendas de "),
                  b("R$ 1,4 milhão"),
                  t(" em dez dias."),
                ),
                li(
                  t("Publicação do passo a passo completo como "),
                  link(
                    "estudo de caso público",
                    "https://larissaferreira.example.com/liquidacao-temporada-de-trilhas",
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
      id: "persona-marketing-pt-education",
      type: "education",
      title: "Formação",
      entries: [
        {
          id: "persona-marketing-pt-education-1",
          fields: {
            institution: plain("Universidade Federal de Santa Catarina"),
            degree: plain(
              "Bacharelado em Administração com ênfase em Marketing",
            ),
            location: plain("Florianópolis, SC"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("Conclusão "),
                b("com louvor"),
                t(
                  ". Disciplinas de comportamento do consumidor, pesquisa de mercado e análise digital. Vice-presidente da empresa júnior de marketing.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-pt-certifications",
      type: "certifications",
      title: "Certificações",
      entries: [
        {
          id: "persona-marketing-pt-certifications-1",
          fields: {
            name: plain("Certificação Google Ads Search"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-pt-certifications-2",
          fields: {
            name: plain("Certificação HubSpot Inbound Marketing"),
            issuer: plain("HubSpot Academy"),
            url: plain("academy.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-pt-certifications-3",
          fields: {
            name: plain("Certificação Google Analytics"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/ga4"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-pt-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-pt-skills-1",
          fields: {
            name: plain("Mídia paga (Google Ads, Meta Ads, LinkedIn)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-pt-skills-2",
          fields: {
            name: plain("Estratégia de SEO e conteúdo"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-pt-skills-3",
          fields: {
            name: plain("Google Analytics 4"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-pt-skills-4",
          fields: {
            name: plain("HubSpot e e-mail marketing"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-pt-skills-5",
          fields: {
            name: plain("Testes A/B e CRO"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-pt-skills-6",
          fields: {
            name: plain("Planejamento de orçamento e projeções"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-pt-skills-7",
          fields: {
            name: plain("Modelagem de atribuição"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-pt-skills-8",
          fields: {
            name: plain("Painéis no Looker Studio"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-pt-skills-9",
          fields: {
            name: plain("Gestão de equipes"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-pt-skills-10",
          fields: { name: plain("Copywriting"), level: plain("Advanced") },
        },
      ],
    },
    {
      id: "persona-marketing-pt-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-pt-languages-1",
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "persona-marketing-pt-languages-2",
          fields: { name: plain("Inglês"), level: plain("Professional") },
        },
        {
          id: "persona-marketing-pt-languages-3",
          fields: { name: plain("Espanhol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
