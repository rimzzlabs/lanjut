import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** 简体中文创意类示例：周婷，品牌设计师（杭州）。 */
export const PERSONA_CREATIVE_ZH: Resume = {
  id: "persona-creative-zh",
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
      firstName: plain("婷"),
      lastName: plain("周"),
      jobTitle: plain("品牌设计师"),
      email: plain("zhouting@example.com"),
      phone: plain("+8613612345678"),
      city: plain("杭州"),
      province: plain("浙江"),
      country: plain("中国"),
    },
    links: [
      {
        id: "persona-creative-zh-link-behance",
        platform: "behance",
        url: "behance.net/zhouting",
      },
      {
        id: "persona-creative-zh-link-website",
        platform: "website",
        url: "zhouting.example.com",
      },
      {
        id: "persona-creative-zh-link-instagram",
        platform: "instagram",
        url: "instagram.com/zhouting.studio",
      },
    ],
  },
  sections: [
    {
      id: "persona-creative-zh-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "persona-creative-zh-summary-1",
          fields: {
            body: prose(
              p(
                t("拥有 "),
                b("9 年"),
                t(
                  "经验的品牌设计师，为消费品和文化机构完成过品牌识别、出版系统和上市推广。擅长把模糊的需求转化为清晰的",
                ),
                i("视觉语言"),
                t(
                  "，让团队在没有设计师在场时也能直接使用。精通字体设计、艺术指导和以工作坊驱动的品牌策略。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-zh-experience",
      type: "experience",
      title: "工作经历",
      entries: [
        {
          id: "persona-creative-zh-experience-1",
          fields: {
            title: plain("高级品牌设计师"),
            company: plain("湖畔品牌工作室"),
            location: plain("杭州"),
            companyContext: plain("拥有 24 名设计师和策略师的独立品牌工作室"),
            website: plain("huopan.example.com"),
            startDate: plain("Feb 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("每年主导 "),
                  b("12 家客户"),
                  t(
                    "的品牌识别项目，从调研到品牌手册，客户涵盖餐饮创业公司和地方博物馆。",
                  ),
                ),
                li(
                  t("重新设计工作室的品牌手册模板，交付时间缩短 "),
                  b("35%"),
                  t("，客户修改轮次从 4 轮减少到 2 轮。"),
                ),
                li(
                  t("担任饮料品牌季节性推广的艺术指导，触达 "),
                  b("240 万"),
                  t("人，并带动门店销量增长 "),
                  b("18%"),
                  t("。"),
                ),
                li(
                  t(
                    "与创始人共同主持为期 2 天的命名与定位工作坊，并撰写后续的策略方案。",
                  ),
                ),
                li(
                  t(
                    "指导 3 名初级设计师，并在每次向客户提案前审核字体和色彩方案。",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-zh-experience-2",
          fields: {
            title: plain("品牌设计师"),
            company: plain("钱塘创意"),
            location: plain("宁波"),
            companyContext: plain(""),
            website: plain("qiantang.example.com"),
            startDate: plain("Jun 2018"),
            endDate: plain("Jan 2021"),
            description: prose(
              ul(
                li(
                  t("为 "),
                  b("20 多个"),
                  t("零售和酒店品牌设计视觉系统，包括标志、包装和导视。"),
                ),
                li(
                  t("为茶叶品牌开发模块化包装系统，在 "),
                  b("14 款"),
                  t("产品上将印刷成本降低 "),
                  b("22%"),
                  t("。"),
                ),
                li(t("与文案协作编写语气指南，供销售和客服团队使用。")),
                li(
                  t("每周向客户展示创意方案，最后一年 "),
                  b("9 次"),
                  t("提案中赢得 "),
                  b("7 次"),
                  t("。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-zh-experience-3",
          fields: {
            title: plain("初级平面设计师"),
            company: plain("青山出版社"),
            location: plain("绍兴"),
            companyContext: plain(""),
            website: plain("qingshan.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("May 2018"),
            description: prose(
              ul(
                li(t("使用 InDesign 为独立出版社排版图书、海报和一本季刊。")),
                li(
                  t("准备印刷文件并校对 "),
                  b("60 多"),
                  t("种图书，重印时零差错。"),
                ),
                li(t("重新设计杂志版式，第一年订阅量增长 "), b("12%"), t("。")),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-zh-education",
      type: "education",
      title: "教育背景",
      entries: [
        {
          id: "persona-creative-zh-education-1",
          fields: {
            institution: plain("中国美术学院"),
            degree: plain("视觉传达设计学士"),
            location: plain("杭州"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("以优异成绩毕业。毕业设计研究"),
                i("小型博物馆的导视系统"),
                t("。担任字体工作室助教。"),
              ),
            ),
          },
        },
        {
          id: "persona-creative-zh-education-2",
          fields: {
            institution: plain("杭州字体工坊"),
            degree: plain("高级字体设计证书"),
            location: plain("杭州"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(t("夜间课程，内容包括字体设计、手写字和可变字体。")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-zh-projects",
      type: "projects",
      title: "项目经历",
      entries: [
        {
          id: "persona-creative-zh-projects-1",
          fields: {
            title: plain("江岸咖啡品牌升级"),
            company: plain("主创设计师"),
            website: plain("zhouting.example.com/jiangan-coffee"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("为地方烘焙品牌设计新的品牌识别、包装和 "),
                  b("6"),
                  t(" 家门店。"),
                ),
                li(t("上线后一个季度内，到店客流增长 "), b("27%"), t("。")),
              ),
            ),
          },
        },
        {
          id: "persona-creative-zh-projects-2",
          fields: {
            title: plain("开放工作室海报系列"),
            company: plain("艺术总监"),
            website: plain("zhouting.example.com/open-studios"),
            startDate: plain("2020"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t("为包含 "),
                  b("40 个工作室"),
                  t("的艺术家联盟指导年度海报系列，采用双色印刷。"),
                ),
                li(
                  t("完整系列见 "),
                  link(
                    "zhouting.example.com",
                    "https://zhouting.example.com/open-studios",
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
      id: "persona-creative-zh-awards",
      type: "custom",
      variant: "list",
      title: "获奖经历",
      entries: [
        {
          id: "persona-creative-zh-awards-1",
          fields: {
            title: plain("包装设计金奖"),
            subtitle: plain("东南设计大奖"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("凭江岸咖啡的包装系统，在 "),
                b("310"),
                t(" 件参赛作品中获选。"),
              ),
            ),
          },
        },
        {
          id: "persona-creative-zh-awards-2",
          fields: {
            title: plain("年度新锐设计师"),
            subtitle: plain("杭州创意协会"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            description: prose(p(t("因钱塘创意的茶叶包装系列获奖。"))),
          },
        },
      ],
    },
    {
      id: "persona-creative-zh-skills",
      type: "skills",
      title: "技能",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-zh-skills-1",
          fields: {
            name: plain("品牌识别设计"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-creative-zh-skills-2",
          fields: { name: plain("字体设计"), level: plain("Expert") },
        },
        {
          id: "persona-creative-zh-skills-3",
          fields: { name: plain("艺术指导"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-zh-skills-4",
          fields: { name: plain("包装设计"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-zh-skills-5",
          fields: { name: plain("Adobe Illustrator"), level: plain("Expert") },
        },
        {
          id: "persona-creative-zh-skills-6",
          fields: { name: plain("Adobe InDesign"), level: plain("Expert") },
        },
        {
          id: "persona-creative-zh-skills-7",
          fields: { name: plain("Figma"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-zh-skills-8",
          fields: {
            name: plain("动效基础（After Effects）"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-creative-zh-skills-9",
          fields: {
            name: plain("工作坊引导"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-zh-skills-10",
          fields: {
            name: plain("与文案协作"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-creative-zh-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-zh-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "persona-creative-zh-languages-2",
          fields: { name: plain("英语"), level: plain("Professional") },
        },
        {
          id: "persona-creative-zh-languages-3",
          fields: { name: plain("日语"), level: plain("Basic") },
        },
      ],
    },
  ],
};
