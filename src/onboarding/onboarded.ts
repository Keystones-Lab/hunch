// Whether first-run setup was finished or skipped, remembered across launches.
const ONBOARDED = "hunch.onboarded";
export const onboarding = {
  done: () => localStorage.getItem(ONBOARDED) === "1",
  finish: () => localStorage.setItem(ONBOARDED, "1"),
};
