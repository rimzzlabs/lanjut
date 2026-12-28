import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** 简体中文示例：陈浩，数据科学家（深圳）。 */
export const PERSONA_TECHNOLOGY_ZH: Resume = {
  id: "persona-technology-zh",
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
      firstName: plain("浩"),
      lastName: plain("陈"),
      jobTitle: plain("数据科学家"),
      email: plain("chenhao@example.com"),
      phone: plain("+8613912345678"),
      city: plain("深圳"),
      province: plain("广东"),
      country: plain("中国"),
    },
    links: [
      {
        id: "persona-technology-zh-link-github",
        platform: "github",
        url: "github.com/chenhao",
      },
      {
        id: "persona-technology-zh-link-kaggle",
        platform: "kaggle",
        url: "kaggle.com/chenhao",
      },
      {
        id: "persona-technology-zh-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/chenhao",
      },
    ],
  },
  sections: [
    {
      id: "persona-technology-zh-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "persona-technology-zh-summary-1",
          fields: {
            body: prose(
              p(
                t("拥有 "),
                b("7 年以上"),
                t(
                  "经验的数据科学家，擅长把杂乱的产品和交易数据转化为可上线的模型。精通 ",
                ),
                b("Python"),
                t("、"),
                b("SQL"),
                t(" 和"),
                i("因果推断"),
                t(
                  "，曾构建预测和排序系统，带来收入与留存的增长。习惯从第一条查询到线上监控全程负责一个项目。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-zh-experience",
      type: "experience",
      title: "工作经历",
      entries: [
        {
          id: "persona-technology-zh-experience-1",
          fields: {
            title: plain("高级数据科学家"),
            company: plain("云岭数据"),
            location: plain("深圳"),
            companyContext: plain("服务 600 家门店的零售数据分析平台"),
            website: plain("yunlingdata.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("使用梯度提升搭建需求预测模型，覆盖 "),
                  b("600"),
                  t(" 家门店，缺货率降低 "),
                  b("18%"),
                  t("。"),
                ),
                li(
                  t(
                    "构建基于 CUPED 方差缩减的实验框架，将测试平均周期从 21 天缩短到 ",
                  ),
                  b("12 天"),
                  t("。"),
                ),
                li(
                  t("将夜间批处理任务迁移为流式管道，预测延迟从 6 小时降至 "),
                  b("4 分钟"),
                  t("。"),
                ),
                li(
                  t("发布开源工具包 "),
                  link(
                    "forecast-kit",
                    "https://github.com/chenhao/forecast-kit",
                  ),
                  t("，被 "),
                  b("5"),
                  t(" 个内部团队采用。"),
                ),
                li(
                  t("指导 "),
                  b("3"),
                  t(
                    " 名分析师，并制定团队在特征、数据泄漏和模型卡方面的检查清单。",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-zh-experience-2",
          fields: {
            title: plain("数据科学家"),
            company: plain("华南零售集团"),
            location: plain("广州"),
            companyContext: plain(""),
            website: plain("huananretail.example.com"),
            startDate: plain("Jun 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("基于 "),
                  b("240 万"),
                  t(" 个会员账户训练流失预测模型，营销活动响应率提升 "),
                  b("22%"),
                  t("，每年节省 "),
                  b("110 万元"),
                  t("优惠成本。"),
                ),
                li(
                  t("为线上商城构建商品排序模型，A/B 测试中加购率提升 "),
                  b("9%"),
                  t("。"),
                ),
                li(
                  t("使用 dbt 和 SQL 自动生成管理层周报，每周为分析师节省约 "),
                  b("10 小时"),
                  t("。"),
                ),
                li(
                  t("搭建"),
                  i("数据质量"),
                  t("检查，在数据进入看板之前发现 "),
                  b("14"),
                  t(" 次源系统表结构变更。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-zh-experience-3",
          fields: {
            title: plain("数据分析师"),
            company: plain("康桥健康"),
            location: plain("杭州"),
            companyContext: plain(""),
            website: plain("kangqiao.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("May 2019"),
            description: prose(
              ul(
                li(
                  t("使用逻辑回归预测患者爽约风险，门诊爽约率降低 "),
                  b("11%"),
                  t("。"),
                ),
                li(
                  t("使用 Tableau 为 "),
                  b("40"),
                  t(" 位门诊负责人搭建看板，取代 "),
                  b("30"),
                  t(" 份手工表格。"),
                ),
                li(
                  t("清洗并合并 3 个系统的计费数据，匹配率达 "),
                  b("97%"),
                  t("。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-zh-projects",
      type: "projects",
      title: "项目经历",
      entries: [
        {
          id: "persona-technology-zh-projects-1",
          fields: {
            title: plain("forecast-kit"),
            company: plain("创建者兼维护者"),
            website: plain("github.com/chenhao/forecast-kit"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("用于层级时间序列预测的开源工具包，GitHub 上有 "),
                  b("900 多"),
                  t("个 Star。"),
                ),
                li(t("包含回测、预测区间和用于定时任务的小型命令行工具。")),
              ),
            ),
          },
        },
        {
          id: "persona-technology-zh-projects-2",
          fields: {
            title: plain("Kaggle 表格赛"),
            company: plain("金牌（前 1%）"),
            website: plain("kaggle.com/chenhao"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("在 "),
                  b("1900"),
                  t(" 支队伍中排名第 "),
                  b("12"),
                  t("，使用堆叠集成和严谨的交叉验证。"),
                ),
                li(t("特征选择笔记本获得 "), b("3000 多"), t("个点赞。")),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-zh-education",
      type: "education",
      title: "教育背景",
      entries: [
        {
          id: "persona-technology-zh-education-1",
          fields: {
            institution: plain("中山大学"),
            degree: plain("统计学硕士"),
            location: plain("广州"),
            startDate: plain("2015"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "绩点 3.9/4.0。论文研究稀疏销售数据的贝叶斯层级模型。担任应用回归课程助教。",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-technology-zh-education-2",
          fields: {
            institution: plain("中山大学"),
            degree: plain("数学学士"),
            location: plain("广州"),
            startDate: plain("2011"),
            endDate: plain("2015"),
            details: prose(p(t("辅修计算机科学。以优异成绩毕业。"))),
          },
        },
      ],
    },
    {
      id: "persona-technology-zh-certifications",
      type: "certifications",
      title: "证书",
      entries: [
        {
          id: "persona-technology-zh-certifications-1",
          fields: {
            name: plain("TensorFlow Developer Certificate"),
            issuer: plain("TensorFlow Certificate Program"),
            url: plain("tensorflow.example.com/certificate"),
          },
        },
        {
          id: "persona-technology-zh-certifications-2",
          fields: {
            name: plain("Professional Data Engineer"),
            issuer: plain("Cloud Skills Institute"),
            url: plain("cloudskills.example.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-technology-zh-publications",
      type: "custom",
      variant: "list",
      title: "论文与演讲",
      entries: [
        {
          id: "persona-technology-zh-publications-1",
          fields: {
            title: plain("A/B 测试方差缩减"),
            subtitle: plain("应用统计学大会"),
            startDate: plain("Oct 2023"),
            endDate: plain("Oct 2023"),
            description: prose(
              p(
                t("分享 "),
                b("CUPED"),
                t(" 的实践，并以 "),
                b("600"),
                t(" 家门店的真实案例说明。"),
              ),
            ),
          },
        },
        {
          id: "persona-technology-zh-publications-2",
          fields: {
            title: plain("大规模层级预测"),
            subtitle: plain("深圳数据科学沙龙"),
            startDate: plain("Mar 2022"),
            endDate: plain("Mar 2022"),
            description: prose(
              p(
                t("面向 "),
                b("250"),
                t(" 位听众的受邀演讲，讲解门店与区域预测的协调方法。"),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-technology-zh-skills",
      type: "skills",
      title: "技能",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-zh-skills-1",
          fields: {
            name: plain("Python (pandas, scikit-learn, PyTorch)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-zh-skills-2",
          fields: { name: plain("SQL"), level: plain("Expert") },
        },
        {
          id: "persona-technology-zh-skills-3",
          fields: {
            name: plain("实验设计与因果推断"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-technology-zh-skills-4",
          fields: {
            name: plain("时间序列预测"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-zh-skills-5",
          fields: {
            name: plain("XGBoost 与 LightGBM"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-zh-skills-6",
          fields: { name: plain("dbt 与 Airflow"), level: plain("Advanced") },
        },
        {
          id: "persona-technology-zh-skills-7",
          fields: {
            name: plain("Tableau 与 Looker"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-technology-zh-skills-8",
          fields: { name: plain("Spark"), level: plain("Intermediate") },
        },
        {
          id: "persona-technology-zh-skills-9",
          fields: {
            name: plain("MLflow 与模型监控"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-technology-zh-skills-10",
          fields: { name: plain("R"), level: plain("Intermediate") },
        },
      ],
    },
    {
      id: "persona-technology-zh-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-technology-zh-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "persona-technology-zh-languages-2",
          fields: { name: plain("英语"), level: plain("Professional") },
        },
        {
          id: "persona-technology-zh-languages-3",
          fields: { name: plain("粤语"), level: plain("Basic") },
        },
      ],
    },
  ],
};
