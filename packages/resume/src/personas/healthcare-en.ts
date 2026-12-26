import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Sample résumé: Hannah Brooks, Registered Nurse in intensive care (Denver, US). */
export const PERSONA_HEALTHCARE_EN: Resume = {
  id: "persona-healthcare-en",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "en",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Hannah"),
      lastName: plain("Brooks"),
      jobTitle: plain("Registered Nurse, Intensive Care"),
      email: plain("hannah.brooks@example.com"),
      phone: plain("+1 303 555 0142"),
      city: plain("Denver"),
      province: plain("Colorado"),
      country: plain("United States"),
    },
    links: [
      {
        id: "persona-healthcare-en-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/hannahbrooksrn",
      },
    ],
  },
  sections: [
    {
      id: "persona-healthcare-en-summary",
      type: "summary",
      title: "Summary",
      entries: [
        {
          id: "persona-healthcare-en-summary-1",
          fields: {
            body: prose(
              p(
                t("Registered Nurse with "),
                b("7 years"),
                t(
                  " of bedside experience in medical and surgical intensive care. Skilled in ventilator management, vasoactive drips, and rapid response, with a steady record of ",
                ),
                i("safe, calm care"),
                t(
                  " under pressure. Mentors new graduates and leads unit projects that cut hospital-acquired infections.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-en-experience",
      type: "experience",
      title: "Professional Experience",
      entries: [
        {
          id: "persona-healthcare-en-experience-1",
          fields: {
            title: plain("Charge Nurse, Medical ICU"),
            company: plain("Front Range Regional Medical Center"),
            location: plain("Denver, CO"),
            companyContext: plain("Level I trauma center with 640 beds"),
            website: plain("frontrangemedical.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Lead a team of "),
                  b("12 nurses"),
                  t(
                    " per shift in a 24-bed unit, assigning patients by acuity and skill mix.",
                  ),
                ),
                li(
                  t(
                    "Co-led a line-care bundle that cut central line infections by ",
                  ),
                  b("38%"),
                  t(" in 12 months, from 1.6 to 1.0 per 1,000 line days."),
                ),
                li(
                  t(
                    "Respond to rapid response and code calls, with a team record of ",
                  ),
                  b("94%"),
                  t(" return of circulation in witnessed arrests."),
                ),
                li(
                  t("Precept "),
                  b("9 new graduate nurses"),
                  t(", and all 9 passed their 12-week competency review."),
                ),
                li(
                  t(
                    "Teach families how to read monitors and care plans, and raised unit family satisfaction scores from 82 to ",
                  ),
                  b("91"),
                  t("."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-en-experience-2",
          fields: {
            title: plain("Staff Nurse, Surgical ICU"),
            company: plain("Mile High University Hospital"),
            location: plain("Aurora, CO"),
            companyContext: plain("Academic hospital with 520 beds"),
            website: plain("milehighuniversity.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Cared for "),
                  b("2 critically ill patients"),
                  t(
                    " per shift after cardiac, thoracic, and transplant surgery, with continuous renal therapy and ECMO support.",
                  ),
                ),
                li(
                  t("Joined the pandemic surge team and managed up to "),
                  b("6 proned ventilated patients"),
                  t(" a shift with respiratory therapists."),
                ),
                li(
                  t(
                    "Built a pain and sedation checklist that shortened mean ventilator time by ",
                  ),
                  b("1.4 days"),
                  t("."),
                ),
                li(
                  t(
                    "Documented in the electronic record with under 2% chart audit errors across 4 quarters.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-en-experience-3",
          fields: {
            title: plain("Registered Nurse, Medical-Surgical Unit"),
            company: plain("Cherry Creek Community Hospital"),
            location: plain("Denver, CO"),
            companyContext: plain("Community hospital with 210 beds"),
            website: plain("cherrycreekhospital.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("Managed a caseload of "),
                  b("5 to 6 patients"),
                  t(
                    " on a 32-bed unit, with timely medication passes above 98%.",
                  ),
                ),
                li(
                  t(
                    "Started early mobility rounds that lowered patient falls by ",
                  ),
                  b("27%"),
                  t(" in the first year."),
                ),
                li(
                  t(
                    "Taught discharge plans to patients and caregivers, and cut 30-day readmissions on the unit by ",
                  ),
                  b("11%"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-en-internship",
      type: "internship",
      title: "Clinical Placements",
      entries: [
        {
          id: "persona-healthcare-en-internship-1",
          fields: {
            title: plain("Nursing Student, Critical Care Practicum"),
            company: plain("Front Range Regional Medical Center"),
            location: plain("Denver, CO"),
            companyContext: plain("Level I trauma center"),
            website: plain("frontrangemedical.example.com"),
            startDate: plain("Jan 2017"),
            endDate: plain("May 2017"),
            description: prose(
              ul(
                li(
                  t("Completed "),
                  b("180 supervised hours"),
                  t(
                    " in the cardiac ICU, caring for post-operative patients under a preceptor.",
                  ),
                ),
                li(
                  t(
                    "Presented a case study on delirium prevention that the unit added to its orientation packet.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-en-internship-2",
          fields: {
            title: plain("Nursing Student, Emergency Department Rotation"),
            company: plain("Cherry Creek Community Hospital"),
            location: plain("Denver, CO"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Sep 2016"),
            endDate: plain("Dec 2016"),
            description: prose(
              ul(
                li(
                  t("Practiced triage and wound care across "),
                  b("120 supervised hours"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-en-organizations",
      type: "organizations",
      title: "Volunteer Work",
      entries: [
        {
          id: "persona-healthcare-en-organizations-1",
          fields: {
            role: plain("Volunteer Nurse"),
            organization: plain("Rocky Mountain Community Health Fair"),
            startDate: plain("Apr 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Run free blood pressure and glucose screening for about "),
                  b("300 residents"),
                  t(" each spring."),
                ),
                li(
                  t(
                    "Refer residents with high readings to clinics that offer sliding-scale care.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-en-organizations-2",
          fields: {
            role: plain("Instructor, Community CPR Day"),
            organization: plain("Colorado Nurses Alliance"),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Trained more than "),
                  b("400 community members"),
                  t(
                    " in hands-only CPR and the use of automated defibrillators.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-en-education",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "persona-healthcare-en-education-1",
          fields: {
            institution: plain("University of the Rockies"),
            degree: plain("Master of Science in Nursing, Nurse Educator"),
            location: plain("Denver, CO"),
            startDate: plain("2021"),
            endDate: plain("2023"),
            details: prose(
              p(
                t(
                  "Part-time program completed while working full time. Capstone: a simulation curriculum for new ICU nurses, now used by two hospitals. See the ",
                ),
                link("program page", "https://rockies.example.com/msn"),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-en-education-2",
          fields: {
            institution: plain("Colorado State College of Nursing"),
            degree: plain("Bachelor of Science in Nursing"),
            location: plain("Fort Collins, CO"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Graduated cum laude with a 3.8 GPA. Member of the student nurses association and the honor society.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-en-certifications",
      type: "certifications",
      title: "Licences and Certifications",
      entries: [
        {
          id: "persona-healthcare-en-certifications-1",
          fields: {
            name: plain("Registered Nurse Licence, State of Colorado"),
            issuer: plain("Colorado State Board of Nursing"),
            url: plain("nursing.colorado.example.com/verify"),
          },
        },
        {
          id: "persona-healthcare-en-certifications-2",
          fields: {
            name: plain("Critical Care Registered Nurse (CCRN)"),
            issuer: plain("American Association of Critical-Care Nurses"),
            url: plain("aacn.example.com/certification"),
          },
        },
        {
          id: "persona-healthcare-en-certifications-3",
          fields: {
            name: plain("Advanced Cardiovascular Life Support (ACLS)"),
            issuer: plain("American Heart Association"),
            url: plain("heart.example.com/acls"),
          },
        },
        {
          id: "persona-healthcare-en-certifications-4",
          fields: {
            name: plain("Basic Life Support (BLS)"),
            issuer: plain("American Heart Association"),
            url: plain("heart.example.com/bls"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-en-skills",
      type: "skills",
      title: "Skills",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-en-skills-1",
          fields: {
            name: plain("Ventilator management"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-en-skills-2",
          fields: {
            name: plain("Hemodynamic monitoring"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-en-skills-3",
          fields: {
            name: plain("Vasoactive and sedation drips"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-en-skills-4",
          fields: {
            name: plain("Continuous renal therapy"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-en-skills-5",
          fields: {
            name: plain("ECMO bedside care"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-en-skills-6",
          fields: {
            name: plain("Rapid response and codes"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-en-skills-7",
          fields: {
            name: plain("Epic electronic health record"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-en-skills-8",
          fields: {
            name: plain("Patient and family education"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-en-skills-9",
          fields: {
            name: plain("Preceptor and unit leadership"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-en-skills-10",
          fields: {
            name: plain("Infection prevention bundles"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-en-languages",
      type: "languages",
      title: "Languages",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-en-languages-1",
          fields: { name: plain("English"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-en-languages-2",
          fields: { name: plain("Spanish"), level: plain("Professional") },
        },
        {
          id: "persona-healthcare-en-languages-3",
          fields: {
            name: plain("American Sign Language"),
            level: plain("Basic"),
          },
        },
      ],
    },
  ],
};
