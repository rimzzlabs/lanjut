import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemplo de negócios em português do Brasil: Camila Rodrigues, analista financeira sênior (FP&A) em Curitiba. */
export const PERSONA_BUSINESS_PT: Resume = {
  id: "persona-business-pt",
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
      firstName: plain("Camila"),
      lastName: plain("Rodrigues"),
      jobTitle: plain("Analista financeira sênior"),
      email: plain("camila.rodrigues@example.com"),
      phone: plain("+5541912345148"),
      city: plain("Curitiba"),
      province: plain("PR"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "persona-business-pt-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/camilarodrigues",
      },
      {
        id: "persona-business-pt-link-website",
        platform: "website",
        url: "camilarodrigues.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-business-pt-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "persona-business-pt-summary-1",
          fields: {
            body: prose(
              p(
                t("Analista financeira com "),
                b("9 anos"),
                t(
                  " de experiência em FP&A e finanças corporativas em bens de consumo e logística. Elabora ",
                ),
                i("projeções baseadas em direcionadores"),
                t(
                  ", orçamentos e relatórios para o conselho que a liderança usa para decidir. Liderou o planejamento de um negócio de ",
                ),
                b("R$ 420 milhões"),
                t(
                  " em receita e reduziu o ciclo mensal de projeção de 9 para 4 dias. Certificada CFA, com forte domínio de Excel, SQL e Power BI.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-pt-experience",
      type: "experience",
      title: "Experiência",
      entries: [
        {
          id: "persona-business-pt-experience-1",
          fields: {
            title: plain("Analista financeira sênior, FP&A"),
            company: plain("Araucária Alimentos"),
            location: plain("Curitiba, PR"),
            companyContext: plain(
              "Fabricante de alimentos embalados com R$ 420 milhões em receita anual",
            ),
            website: plain("araucariaalimentos.example.com"),
            startDate: plain("Apr 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Responsabilidade pelo orçamento anual e pelo "),
                  b("plano de 3 anos"),
                  t(" da divisão de snacks, com "),
                  b("R$ 420 milhões"),
                  t(" em receita e 14 centros de custo."),
                ),
                li(
                  t(
                    "Reconstrução da projeção contínua como um modelo baseado em direcionadores, com precisão de 88 % para ",
                  ),
                  b("96 %"),
                  t(" em dois trimestres."),
                ),
                li(
                  t("Identificação de "),
                  b("R$ 6,8 milhões"),
                  t(
                    " em economia de verba comercial, por análise de retorno das promoções adotada pelas lideranças de vendas e marketing.",
                  ),
                ),
                li(
                  t("Redução do ciclo mensal de projeção de 9 dias para "),
                  b("4 dias"),
                  t(" com a automação da extração de dados em SQL e Power BI."),
                ),
                li(
                  t(
                    "Apresentação dos resultados trimestrais ao CFO e ao conselho e mentoria de dois analistas juniores.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-pt-experience-2",
          fields: {
            title: plain("Analista financeira"),
            company: plain("Rota Sul Logística"),
            location: plain("Joinville, SC"),
            companyContext: plain(
              "Transportadora regional de cargas com 1.200 caminhões",
            ),
            website: plain("rotasul.example.com"),
            startDate: plain("Aug 2018"),
            endDate: plain("Mar 2021"),
            description: prose(
              ul(
                li(
                  t("Modelagem da rentabilidade de "),
                  b("220"),
                  t(
                    " rotas de frete e revisão de preços das 30 mais fracas, com ",
                  ),
                  b("R$ 3,1 milhões"),
                  t(" de margem adicional."),
                ),
                li(
                  t(
                    "Elaboração do plano de investimentos para uma renovação de frota de ",
                  ),
                  b("R$ 45 milhões"),
                  t(
                    ", com cenários de arrendamento e compra revisados pelo CFO.",
                  ),
                ),
                li(
                  t(
                    "Redução da variação entre orçamento e custo real de combustível de 11 % para ",
                  ),
                  b("4 %"),
                  t(" com um painel semanal de proteção cambial e de preços."),
                ),
                li(
                  t("Apoio ao "),
                  link(
                    "estudo de eletrificação da frota",
                    "https://example.com/rotasul-estudo-ev",
                  ),
                  t(" com um modelo de custo total de propriedade."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-pt-experience-3",
          fields: {
            title: plain("Analista contábil"),
            company: plain("Serra Azul Capital"),
            location: plain("Curitiba, PR"),
            companyContext: plain(""),
            website: plain("serraazulcapital.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t("Fechamento mensal dos livros de "),
                  b("12"),
                  t(
                    " empresas da carteira e conciliação dos saldos entre empresas do grupo até zerar as diferenças.",
                  ),
                ),
                li(
                  t("Automação da planilha de consolidação, com economia de "),
                  b("15 horas"),
                  t(" por fechamento."),
                ),
                li(
                  t(
                    "Apoio a duas auditorias externas sem apontamentos relevantes.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-pt-internship",
      type: "internship",
      title: "Estágios",
      entries: [
        {
          id: "persona-business-pt-internship-1",
          fields: {
            title: plain("Estagiária de finanças (verão)"),
            company: plain("Banco Pinheiro"),
            location: plain("Porto Alegre, RS"),
            companyContext: plain("Banco regional de varejo"),
            website: plain("bancopinheiro.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Análise de "),
                  b("1.500"),
                  t(
                    " processos de crédito de pequenas empresas, com 40 sinalizados por falta de dados de garantias.",
                  ),
                ),
                li(
                  t("Elaboração de uma projeção de depósitos de "),
                  b("12 meses"),
                  t(
                    " usada pela equipe da agência no planejamento de liquidez.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-pt-education",
      type: "education",
      title: "Formação",
      entries: [
        {
          id: "persona-business-pt-education-1",
          fields: {
            institution: plain("Escola de Negócios do Sul"),
            degree: plain("MBA em Finanças Corporativas (meio período)"),
            location: plain("Curitiba, PR"),
            startDate: plain("2019"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "Conclusão com distinção. Disciplinas de avaliação de empresas, estrutura de capital e modelagem financeira. Finalista do concurso nacional de casos.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-pt-education-2",
          fields: {
            institution: plain("Universidade Federal do Paraná"),
            degree: plain("Bacharelado em Administração, ênfase em Finanças"),
            location: plain("Curitiba, PR"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "Média 8,7. Quadro de honra por seis semestres. Tesoureira do Clube de Investimentos, que geria um fundo estudantil de ",
                ),
                b("R$ 80.000"),
                t("."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-pt-certifications",
      type: "certifications",
      title: "Certificações",
      entries: [
        {
          id: "persona-business-pt-certifications-1",
          fields: {
            name: plain("Chartered Financial Analyst (CFA)"),
            issuer: plain("CFA Institute"),
            url: plain("cfainstitute.org/verify"),
          },
        },
        {
          id: "persona-business-pt-certifications-2",
          fields: {
            name: plain("Financial Modeling & Valuation Analyst (FMVA)"),
            issuer: plain("Corporate Finance Institute"),
            url: plain("corporatefinanceinstitute.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-business-pt-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-pt-skills-1",
          fields: {
            name: plain("Modelagem financeira"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-pt-skills-2",
          fields: {
            name: plain("Orçamento e projeções"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-pt-skills-3",
          fields: {
            name: plain("Excel (Power Query, VBA)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-pt-skills-4",
          fields: {
            name: plain("Análise de variações"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-business-pt-skills-5",
          fields: { name: plain("SQL"), level: plain("Advanced") },
        },
        {
          id: "persona-business-pt-skills-6",
          fields: { name: plain("Power BI"), level: plain("Advanced") },
        },
        {
          id: "persona-business-pt-skills-7",
          fields: {
            name: plain("SAP e Oracle EPM"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-business-pt-skills-8",
          fields: {
            name: plain("Avaliação de empresas (DCF, múltiplos)"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-business-pt-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-pt-languages-1",
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "persona-business-pt-languages-2",
          fields: { name: plain("Inglês"), level: plain("Professional") },
        },
        {
          id: "persona-business-pt-languages-3",
          fields: { name: plain("Espanhol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
