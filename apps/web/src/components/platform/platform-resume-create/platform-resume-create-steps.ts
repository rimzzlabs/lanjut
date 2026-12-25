export const CREATE_STEPS = ["template", "content"] as const;
export type CreateStep = (typeof CREATE_STEPS)[number];

export const CREATE_STEP_LABEL_KEYS: Record<CreateStep, string> = {
  template: "stepTemplate",
  content: "stepContent",
};

export const CREATE_STEP_NUMBER: Record<CreateStep, number> = {
  template: 1,
  content: 2,
};
