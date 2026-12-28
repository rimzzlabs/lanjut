import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** 简体中文商务类示例：李佳，高级财务分析师（上海）。 */
export const PERSONA_BUSINESS_ZH: Resume = {
  id: "persona-business-zh",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "zh",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("佳"),
      lastName: plain("李"),
      jobTitle: plain("高级财务分析师"),
      email: plain("lijia@example.com"),
      phone: plain("+8613901234148"),
      city: plain("上海"),
      province: plain("上海"),
      country: plain("中国"),
    },
    links: [
      {
        id: "persona-business-zh-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/lijia",
      },
      {
        id: "persona-business-zh-link-website",
        platform: "website",
        url: "lijia.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-business-zh-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "persona-business-zh-summary-1",
          fields: {
            body: prose(
              p(
                t("拥有 "),
                b("9 年"),
                t(
                  "经验的财务分析师，长期从事快消和物流行业的财务规划与分析（FP&A）及公司财务工作。擅长编制",
                ),
                i("业务驱动的滚动预测"),
                t("、预算和董事会报告，为管理层决策提供依据。曾主导年收入 "),
                b("4.2 亿元"),
                t(
                  "业务的规划工作，并将月度预测周期从 9 天缩短到 4 天。持有 CFA 和注册会计师资格，精通 Excel、SQL 和 Power BI。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-zh-experience",
      type: "experience",
      title: "工作经历",
      entries: [
        {
          id: "persona-business-zh-experience-1",
          fields: {
            title: plain("高级财务分析师"),
            company: plain("申江食品集团"),
            location: plain("上海"),
            companyContext: plain("年收入 4.2 亿元的包装食品制造商"),
            website: plain("shenjiang.example.com"),
            startDate: plain("Apr 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("负责休闲食品事业部的年度预算和 "),
                  b("3 年规划"),
                  t("，涉及 "),
                  b("4.2 亿元"),
                  t("收入和 14 个成本中心。"),
                ),
                li(
                  t(
                    "把滚动预测重建为业务驱动模型，两个季度内将预测准确率从 88% 提升到 ",
                  ),
                  b("96%"),
                  t("。"),
                ),
                li(
                  t("通过促销投入回报分析发现 "),
                  b("680 万元"),
                  t("的可节省费用，方案被销售和市场负责人采纳。"),
                ),
                li(
                  t(
                    "用 SQL 和 Power BI 自动提取数据，将月度预测周期从 9 天缩短到 ",
                  ),
                  b("4 天"),
                  t("。"),
                ),
                li(
                  t(
                    "向首席财务官和董事会汇报季度业绩，并指导 2 名初级分析师。",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-zh-experience-2",
          fields: {
            title: plain("财务分析师"),
            company: plain("东海物流"),
            location: plain("宁波"),
            companyContext: plain("拥有 1200 辆货车的区域性货运公司"),
            website: plain("donghai.example.com"),
            startDate: plain("Aug 2018"),
            endDate: plain("Mar 2021"),
            description: prose(
              ul(
                li(
                  t("为 "),
                  b("220 条"),
                  t("货运线路建立盈利模型，并重新定价最弱的 30 条，新增毛利 "),
                  b("310 万元"),
                  t("。"),
                ),
                li(
                  t("编制 "),
                  b("4500 万元"),
                  t(
                    "车队更新的资本计划，包含租赁与购买两种情景，并通过首席财务官审核。",
                  ),
                ),
                li(
                  t(
                    "搭建每周油价与汇率看板，将燃油预算与实际的偏差从 11% 降到 ",
                  ),
                  b("4%"),
                  t("。"),
                ),
                li(
                  t("协助完成"),
                  link(
                    "车队电动化研究",
                    "https://example.com/donghai-ev-study",
                  ),
                  t("，建立全生命周期成本模型。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-zh-experience-3",
          fields: {
            title: plain("会计"),
            company: plain("云衡资本"),
            location: plain("上海"),
            companyContext: plain(""),
            website: plain("yunheng.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t("每月完成 "),
                  b("12 家"),
                  t("被投企业的账务结账，并核对集团内部往来直至差异清零。"),
                ),
                li(
                  t("自动化合并报表工作簿，每次结账节省 "),
                  b("15 小时"),
                  t("。"),
                ),
                li(t("配合 2 次外部审计，均无重大审计发现。")),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-zh-internship",
      type: "internship",
      title: "实习经历",
      entries: [
        {
          id: "persona-business-zh-internship-1",
          fields: {
            title: plain("暑期金融助理"),
            company: plain("江南银行"),
            location: plain("杭州"),
            companyContext: plain("区域性零售银行"),
            website: plain("jiangnanbank.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("分析 "),
                  b("1500 份"),
                  t("小微企业贷款档案，标出 40 份缺少抵押物数据的档案。"),
                ),
                li(
                  t("建立 "),
                  b("12 个月"),
                  t("的存款预测，供网点团队做流动性规划。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-zh-education",
      type: "education",
      title: "教育背景",
      entries: [
        {
          id: "persona-business-zh-education-1",
          fields: {
            institution: plain("复旦大学管理学院"),
            degree: plain("MBA，公司金融"),
            location: plain("上海"),
            startDate: plain("2019"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "在职攻读，以优异成绩毕业。修读企业估值、资本结构和财务建模课程，入围全国案例大赛决赛。",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-zh-education-2",
          fields: {
            institution: plain("上海财经大学"),
            degree: plain("学士，金融学"),
            location: plain("上海"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "专业排名前 10%，连续 6 个学期获奖学金。担任投资协会财务负责人，管理 ",
                ),
                b("8 万元"),
                t("学生基金。"),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-zh-certifications",
      type: "certifications",
      title: "证书",
      entries: [
        {
          id: "persona-business-zh-certifications-1",
          fields: {
            name: plain("特许金融分析师 (CFA)"),
            issuer: plain("CFA Institute"),
            url: plain("cfainstitute.org/verify"),
          },
        },
        {
          id: "persona-business-zh-certifications-2",
          fields: {
            name: plain("注册会计师 (CPA)"),
            issuer: plain("中国注册会计师协会"),
            url: plain("cicpa.example.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-business-zh-skills",
      type: "skills",
      title: "技能",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-zh-skills-1",
          fields: { name: plain("财务建模"), level: plain("Expert") },
        },
        {
          id: "persona-business-zh-skills-2",
          fields: { name: plain("预算与预测"), level: plain("Expert") },
        },
        {
          id: "persona-business-zh-skills-3",
          fields: {
            name: plain("Excel (Power Query, VBA)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-zh-skills-4",
          fields: { name: plain("差异分析"), level: plain("Advanced") },
        },
        {
          id: "persona-business-zh-skills-5",
          fields: { name: plain("SQL"), level: plain("Advanced") },
        },
        {
          id: "persona-business-zh-skills-6",
          fields: { name: plain("Power BI"), level: plain("Advanced") },
        },
        {
          id: "persona-business-zh-skills-7",
          fields: {
            name: plain("SAP 与 Oracle EPM"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-business-zh-skills-8",
          fields: {
            name: plain("企业估值 (DCF, 可比公司)"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-business-zh-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-zh-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "persona-business-zh-languages-2",
          fields: { name: plain("英语"), level: plain("Professional") },
        },
        {
          id: "persona-business-zh-languages-3",
          fields: { name: plain("日语"), level: plain("Basic") },
        },
      ],
    },
  ],
};
