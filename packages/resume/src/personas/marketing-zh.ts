import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** 简体中文营销类示例：吴倩，数字营销经理（广州）。 */
export const PERSONA_MARKETING_ZH: Resume = {
  id: "persona-marketing-zh",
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
      firstName: plain("倩"),
      lastName: plain("吴"),
      jobTitle: plain("数字营销经理"),
      email: plain("wuqian@example.com"),
      phone: plain("+8613802013588"),
      city: plain("广州"),
      province: plain("广东"),
      country: plain("中国"),
    },
    links: [
      {
        id: "persona-marketing-zh-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/wuqian",
      },
      {
        id: "persona-marketing-zh-link-website",
        platform: "website",
        url: "wuqian.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-marketing-zh-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "persona-marketing-zh-summary-1",
          fields: {
            body: prose(
              p(
                t("拥有 "),
                b("7 年"),
                t(
                  "增长、内容和付费媒体经验的数字营销经理，服务过 B2B SaaS 和电商品牌。累计管理超过 ",
                ),
                b("3000 万元"),
                t("的年度广告预算，搭建"),
                i("全漏斗营销体系"),
                t(
                  "，在线索持续增长的同时降低获客成本。与销售、产品和设计团队紧密合作，把数据变成按时上线的营销活动。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-zh-experience",
      type: "experience",
      title: "工作经历",
      entries: [
        {
          id: "persona-marketing-zh-experience-1",
          fields: {
            title: plain("数字营销经理"),
            company: plain("明浪软件科技"),
            location: plain("广州，广东"),
            companyContext: plain("为 6000 家中型企业团队提供工作流软件"),
            website: plain("minglang.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("负责每年 "),
                  b("2000 万元"),
                  t(
                    "的付费预算，覆盖 Google Ads、LinkedIn 和 Meta Ads，合格线索成本降低 ",
                  ),
                  b("34%"),
                  t("。"),
                ),
                li(
                  t(
                    "在 HubSpot 中重建生命周期邮件体系，两个季度内将试用转付费率由 9% 提升到 ",
                  ),
                  b("14%"),
                  t("。"),
                ),
                li(
                  t(
                    "主导包含 60 篇文章的 SEO 与内容计划，18 个月内自然注册量增长 ",
                  ),
                  b("120%"),
                  t("。"),
                ),
                li(
                  t(
                    "在 Google Analytics 4 和 Looker Studio 中搭建多触点归因，把 ",
                  ),
                  b("400 万元"),
                  t("预算调整到效果最好的渠道。"),
                ),
                li(
                  t(
                    "管理由四名营销人员和两名自由职业者组成的团队，并与销售负责人召开每周增长复盘会。",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-zh-experience-2",
          fields: {
            title: plain("增长营销专员"),
            company: plain("北岭户外用品"),
            location: plain("深圳，广东"),
            companyContext: plain("年销售额 2.7 亿元的户外装备电商"),
            website: plain("beiling-outdoor.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("负责搜索广告和社交广告投放，综合广告投资回报率达 "),
                  b("4.6 倍"),
                  t("。"),
                ),
                li(
                  t("上线 12 封邮件的购物车挽回流程，第一年挽回 "),
                  b("220 万元"),
                  t("销售额。"),
                ),
                li(
                  t("完成 "),
                  b("45 次"),
                  t("落地页 A/B 测试，将网站转化率由 1.8% 提升到 2.7%。"),
                ),
                li(
                  t("通过抽奖活动和会员注册，将邮件订阅用户由 4 万增加到 "),
                  b("11 万"),
                  t("。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-zh-experience-3",
          fields: {
            title: plain("营销助理"),
            company: plain("珠江数码传媒"),
            location: plain("广州，广东"),
            companyContext: plain(""),
            website: plain("zhujiang-media.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t("为 "),
                  b("12 家"),
                  t("本地客户撰写并排期社交媒体内容，平均互动率 5.2%。"),
                ),
                li(
                  t("用 Google Analytics 制作月度效果报告，客户据此制定预算。"),
                ),
                li(
                  t("统筹 20 场活动和线上讲座，累计报名 "),
                  b("3500 人"),
                  t("。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-zh-projects",
      type: "projects",
      title: "项目经历",
      entries: [
        {
          id: "persona-marketing-zh-projects-1",
          fields: {
            title: plain("明浪春季新品发布"),
            company: plain("活动负责人"),
            website: plain("minglang.example.com/launch"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              ul(
                li(
                  t(
                    "统筹为期六周的发布活动，覆盖付费、邮件和合作伙伴渠道，预算 ",
                  ),
                  b("320 万元"),
                  t("。"),
                ),
                li(
                  t("获得 "),
                  b("2100 个"),
                  t("合格产品演示预约，超出目标 "),
                  b("28%"),
                  t("，单个演示成本 1500 元。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-zh-projects-2",
          fields: {
            title: plain("徒步季大促"),
            company: plain("付费媒体负责人"),
            website: plain("beiling-outdoor.example.com/sale"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("管理 130 万元付费预算，十天内实现销售额 "),
                  b("1000 万元"),
                  t("。"),
                ),
                li(
                  t("将完整打法整理为"),
                  link(
                    "公开案例",
                    "https://wuqian.example.com/trail-season-sale",
                  ),
                  t("。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-zh-education",
      type: "education",
      title: "教育背景",
      entries: [
        {
          id: "persona-marketing-zh-education-1",
          fields: {
            institution: plain("中山大学"),
            degree: plain("市场营销学士"),
            location: plain("广州，广东"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("以"),
                b("优异成绩"),
                t(
                  "毕业。修读消费者行为、市场调研和数字分析课程。担任学生市场营销协会副会长。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-zh-certifications",
      type: "certifications",
      title: "证书",
      entries: [
        {
          id: "persona-marketing-zh-certifications-1",
          fields: {
            name: plain("Google Ads 搜索广告认证"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-zh-certifications-2",
          fields: {
            name: plain("HubSpot 入站营销认证"),
            issuer: plain("HubSpot Academy"),
            url: plain("academy.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-zh-certifications-3",
          fields: {
            name: plain("Google Analytics 认证"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/ga4"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-zh-skills",
      type: "skills",
      title: "技能",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-zh-skills-1",
          fields: {
            name: plain("付费媒体（Google Ads、Meta Ads、LinkedIn）"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-zh-skills-2",
          fields: { name: plain("SEO 与内容策略"), level: plain("Expert") },
        },
        {
          id: "persona-marketing-zh-skills-3",
          fields: {
            name: plain("Google Analytics 4"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-zh-skills-4",
          fields: {
            name: plain("HubSpot 与邮件营销"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-zh-skills-5",
          fields: {
            name: plain("A/B 测试与转化优化"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-zh-skills-6",
          fields: { name: plain("预算规划与预测"), level: plain("Advanced") },
        },
        {
          id: "persona-marketing-zh-skills-7",
          fields: { name: plain("归因建模"), level: plain("Intermediate") },
        },
        {
          id: "persona-marketing-zh-skills-8",
          fields: {
            name: plain("Looker Studio 看板"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-zh-skills-9",
          fields: { name: plain("团队管理"), level: plain("Advanced") },
        },
        {
          id: "persona-marketing-zh-skills-10",
          fields: { name: plain("文案写作"), level: plain("Advanced") },
        },
      ],
    },
    {
      id: "persona-marketing-zh-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-zh-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "persona-marketing-zh-languages-2",
          fields: { name: plain("英语"), level: plain("Professional") },
        },
        {
          id: "persona-marketing-zh-languages-3",
          fields: { name: plain("日语"), level: plain("Basic") },
        },
      ],
    },
  ],
};
