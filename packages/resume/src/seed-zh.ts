import { b, i, li, link, p, plain, prose, t, ul } from "./seed-runs";
import type { Resume } from "./types";
import { CURRENT_SCHEMA_VERSION } from "./types";

/** 简体中文示例，内容与 `SEED_RESUME` 相同。日期和等级保持英文存储形式，文档语言在渲染时翻译。 */
export const SEED_RESUME_ZH: Resume = {
  id: "seed",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled résumé",
  templateId: "awal",
  language: "zh",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("晓雯"),
      lastName: plain("林"),
      jobTitle: plain("软件工程师"),
      email: plain("linxiaowen@example.com"),
      phone: plain("+8613812345678"),
      city: plain("北京"),
      province: plain("北京"),
      country: plain("中国"),
    },
    links: [
      {
        id: "seed-link-website",
        platform: "website",
        url: "linxiaowen.dev",
      },
      {
        id: "seed-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/linxiaowen",
      },
      {
        id: "seed-link-github",
        platform: "github",
        url: "github.com/linxiaowen",
      },
    ],
  },
  sections: [
    {
      id: "seed-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "seed-summary-1",
          fields: {
            body: prose(
              p(
                t("拥有 "),
                b("8 年以上"),
                t(
                  "经验的软件工程师，长期为金融科技和 SaaS 产品构建可靠的 Web 服务与应用。精通 ",
                ),
                b("TypeScript"),
                t("、"),
                b("Go"),
                t(" 和 PostgreSQL，专注于"),
                i("系统可靠性"),
                t(
                  "和可量化的业务成果。擅长带领项目从构想走到上线运维，并指导团队成员成长。",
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
      title: "工作经历",
      entries: [
        {
          id: "seed-experience-1",
          fields: {
            title: plain("高级软件工程师"),
            company: plain("星河支付"),
            location: plain("北京"),
            companyContext: plain("服务 200 万商户的 B2B 支付平台"),
            website: plain("acme.example.com"),
            startDate: plain("Mar 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "主导将 20 万行代码的单体应用迁移为带类型的服务，线上事故减少 ",
                  ),
                  b("40%"),
                  t("。"),
                ),
                li(
                  t("设计支付对账流水线，每个结算周期的准确率达 "),
                  b("99.99%"),
                  t("。"),
                ),
                li(
                  t("通过查询调优和缓存，将 API 的 p95 延迟降低 "),
                  b("55%"),
                  t("，从 480 ms 降至 "),
                  b("210 ms"),
                  t("。"),
                ),
                li(
                  t("使用 Kafka 搭建实时事件服务，为每周 "),
                  b("1.2 万"),
                  t("活跃用户的数据看板提供数据。"),
                ),
                li(
                  t("维护开源项目 "),
                  link("pg-jobs", "https://github.com/linxiaowen/pg-jobs"),
                  t("，一个基于 PostgreSQL 的任务队列，获得 "),
                  b("2000 多"),
                  t("个 Star。"),
                ),
                li(
                  t("指导 4 名工程师，并制定团队的代码评审、测试和发布规范。"),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-2",
          fields: {
            title: plain("软件工程师"),
            company: plain("远景数据"),
            location: plain("远程"),
            companyContext: plain(""),
            website: plain("globex.example.com"),
            startDate: plain("Jul 2018"),
            endDate: plain("Feb 2022"),
            description: prose(
              ul(
                li(
                  t("搭建客户分析看板背后的报表 API，每周服务 "),
                  b("1.2 万"),
                  t("活跃用户。"),
                ),
                li(
                  t("引入 CI 流水线和共享服务模板，功能交付速度提升约 "),
                  b("30%"),
                  t("。"),
                ),
                li(
                  t(
                    "推行功能开关和 A/B 测试（GrowthBook），让每次变更都能灰度发布并衡量效果。",
                  ),
                ),
                li(
                  t(
                    "通过健康检查、重试机制和值班手册，将核心服务可用性提升至 ",
                  ),
                  b("99.95%"),
                  t("。"),
                ),
              ),
            ),
          },
        },
        {
          id: "seed-experience-3",
          fields: {
            title: plain("初级软件工程师"),
            company: plain("新锐软件"),
            location: plain("杭州"),
            companyContext: plain(""),
            website: plain("initech.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("Jun 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "使用 Node.js 和 PostgreSQL 为大客户开发内部工具和 REST API。",
                  ),
                ),
                li(
                  t("实现回归测试自动化，手工测试时间减少 "),
                  b("20%"),
                  t("。"),
                ),
                li(t("发布一个数据校验库，至今仍被 3 个内部应用使用。")),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-internship",
      type: "internship",
      title: "实习经历",
      entries: [
        {
          id: "seed-internship-1",
          fields: {
            title: plain("软件工程师（实习）"),
            company: plain("极光科技"),
            location: plain("深圳"),
            companyContext: plain("生产互联消费设备的科技公司"),
            website: plain("hooli.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("使用 "),
                  b("Go"),
                  t(" 开发设备配置 API，到暑期结束时已被整个内测组使用。"),
                ),
                li(
                  t("编写团队首批集成测试，使共享 API 包的覆盖率达到 "),
                  b("70%"),
                  t("。"),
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
      title: "项目经历",
      entries: [
        {
          id: "seed-projects-1",
          fields: {
            title: plain("pg-jobs"),
            company: plain("创建者兼维护者"),
            website: plain("github.com/linxiaowen/pg-jobs"),
            startDate: plain("2020"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("基于 PostgreSQL 的 Node.js 开源任务队列，获得 "),
                  b("2000 多"),
                  t("个 Star，超过 40 位贡献者。"),
                ),
                li(t("已在多个支付和 SaaS 团队的生产环境中运行后台任务。")),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "seed-organizations",
      type: "organizations",
      title: "社团经历",
      entries: [
        {
          id: "seed-organizations-1",
          fields: {
            role: plain("组织者"),
            organization: plain("北京后端技术沙龙"),
            startDate: plain("Jan 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("为拥有 "),
                  b("1800 名成员"),
                  t("的社区策划每月分享，并协调讲者、场地和赞助商。"),
                ),
                li(t("设计闪电演讲形式，让 30 多位首次演讲的新人登台。")),
              ),
            ),
          },
        },
        {
          id: "seed-organizations-2",
          fields: {
            role: plain("主席"),
            organization: plain("清华大学编程俱乐部"),
            startDate: plain("2016"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("将俱乐部成员从 30 人发展到 "),
                  b("120 人"),
                  t("，并每周举办实践工作坊。"),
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
      title: "教育背景",
      entries: [
        {
          id: "seed-education-1",
          fields: {
            institution: plain("清华大学"),
            degree: plain("计算机科学学士"),
            location: plain("北京"),
            startDate: plain("2014"),
            endDate: plain("2018"),
            details: prose(
              p(
                t(
                  "以优异成绩毕业（绩点 3.8/4.0）。修读人机交互、分布式系统和算法课程，担任校园 Web 开发社团负责人。",
                ),
              ),
            ),
          },
        },
        {
          id: "seed-education-2",
          fields: {
            institution: plain("Recurse Center"),
            degree: plain("软件工程驻留计划"),
            location: plain("纽约"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(t("自主驱动的驻留计划，专注于系统编程、编译器和开源贡献。")),
            ),
          },
        },
      ],
    },
    {
      id: "seed-certifications",
      type: "certifications",
      title: "证书",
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
      title: "技能",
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
            name: plain("GraphQL 与 REST API"),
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
            name: plain("测试（Playwright、Vitest）"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-8",
          fields: {
            name: plain("Kafka 与事件流"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-9",
          fields: {
            name: plain("AWS（ECS、RDS、S3）"),
            level: plain("Advanced"),
          },
        },
        {
          id: "seed-skills-10",
          fields: {
            name: plain("CI/CD 与 Docker"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "seed-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "seed-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "seed-languages-2",
          fields: { name: plain("英语"), level: plain("Professional") },
        },
        {
          id: "seed-languages-3",
          fields: { name: plain("日语"), level: plain("Conversational") },
        },
      ],
    },
  ],
};
