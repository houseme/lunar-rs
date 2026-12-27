"use strict";

const byId = (id) => document.getElementById(id);
const date = byId("date");
const dayMs = 86400000;
const earliest = Date.parse(date.min);
const latest = Date.parse(date.max);
let chinese = false;

function localToday() {
  const now = new Date();
  return Date.UTC(now.getFullYear(), now.getMonth(), now.getDate());
}

let selectedDay = localToday();

// Use whole civil days, independent of local time zones and daylight saving.
function calendarFor(timestamp) {
  const year = new Date(timestamp).getUTCFullYear();
  const day = timestamp / dayMs;
  const current = calendarYears[year];
  const lunar = day < current.months[0] ? calendarYears[year - 1] : current;
  const index = lunar.months.findLastIndex(start => start <= day);
  const leap = lunar.leap !== 0 && index === lunar.leap;
  const month = index + 1 - Number(lunar.leap !== 0 && index >= lunar.leap);
  const monthDay = day - lunar.months[index] + 1;
  const term = current.terms.findLastIndex(start => start <= day);
  return {
    lunar: [
      (leap ? "闰" : "") + lunarMonths[month] + "月" + lunarDays[monthDay],
      (leap ? "Leap " : "") + "Month " + month + ", Day " + monthDay
    ],
    ganzhi: lunar.ganzhi,
    zodiac: lunar.zodiac,
    // Before Minor Cold in January, the previous winter solstice is still in effect.
    term: termNames.at(term)
  };
}

function showDay(timestamp) {
  selectedDay = Math.max(earliest, Math.min(latest, timestamp));
  date.valueAsNumber = selectedDay;
  byId("formatted-date").textContent = new Date(selectedDay).toLocaleDateString(chinese ? "zh-CN" : "en-US", {
    year: "numeric", month: "short", day: "numeric", timeZone: "UTC"
  });
  byId("previous").disabled = selectedDay === earliest;
  byId("next").disabled = selectedDay === latest;
  for (const [key, [zh, en]] of Object.entries(calendarFor(selectedDay))) {
    const name = document.createElement("strong");
    name.lang = "zh-CN";
    name.textContent = zh;
    const meaning = document.createElement("span");
    meaning.lang = "en";
    meaning.textContent = en;
    meaning.hidden = chinese;
    byId(key).replaceChildren(name, meaning);
  }
}

date.addEventListener("change", () => {
  if (date.validity.valid) showDay(date.valueAsNumber);
  else date.reportValidity();
});
date.addEventListener("blur", () => {
  if (!date.validity.valid) date.valueAsNumber = selectedDay;
});
byId("previous").onclick = () => showDay(selectedDay - dayMs);
byId("next").onclick = () => showDay(selectedDay + dayMs);
byId("today").onclick = () => showDay(localToday());

const menu = byId("menu");
const nav = byId("navigation");
function setMenu(open) {
  nav.classList.toggle("open", open);
  menu.setAttribute("aria-expanded", open);
  if (open) nav.querySelector("a").focus({ preventScroll: true });
}
menu.onclick = () => setMenu(!nav.classList.contains("open"));
document.addEventListener("click", event => {
  if (!menu.contains(event.target)) setMenu(false);
});
document.addEventListener("keydown", event => {
  if (event.key === "Escape" && nav.classList.contains("open")) {
    setMenu(false);
    menu.focus();
  }
});

const links = [...nav.querySelectorAll("a")];
const sections = links.map(link => document.querySelector(link.hash));
function highlightSection() {
  const atBottom = window.scrollY + innerHeight >= document.documentElement.scrollHeight - 2;
  const active = atBottom ? sections.at(-1) : sections.findLast(section =>
    section.getBoundingClientRect().top <= innerHeight * 0.35
  ) || sections[0];
  for (const link of links) {
    if (link.hash === "#" + active.id) link.setAttribute("aria-current", "location");
    else link.removeAttribute("aria-current");
  }
}
window.addEventListener("scroll", highlightSection, { passive: true });
window.addEventListener("resize", highlightSection);

const output = {
  convert: byId("result").textContent,
  terms: "2012-09-07 13:29:01",
  events: "SolarOtherFestival 世界骑行日\nHoliday 中秋节\nHolidayPeriod 中秋节"
};
const examples = document.querySelectorAll("[data-example]");
for (const button of examples) {
  button.onclick = () => {
    const key = button.dataset.example;
    for (const option of examples) {
      option.setAttribute("aria-pressed", option === button);
      byId(option.dataset.example).hidden = option !== button;
    }
    document.querySelector(".editor .copy").dataset.copy = key;
    byId("result").textContent = output[key];
  };
}

let noticeTimer;
for (const button of document.querySelectorAll("[data-copy]")) {
  button.onclick = async () => {
    const source = byId(button.dataset.copy);
    const icon = button.querySelector("use");
    const notice = byId("notice");
    try {
      await navigator.clipboard.writeText(source.textContent);
      notice.textContent = chinese ? "已复制" : "Copied to clipboard";
      icon.setAttribute("href", "#check");
      setTimeout(() => icon.setAttribute("href", "#copy"), 1800);
    } catch {
      window.getSelection().selectAllChildren(source);
      notice.textContent = chinese ? "已选中文本，请手动复制" : "Text selected. Copy it manually.";
    }
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => notice.textContent = "", 2000);
  };
}

// English is in the HTML so a fresh visit always has an English first render.
const languages = document.querySelectorAll("[data-lang]");
const translations = document.querySelectorAll("[data-zh], [data-zh-label]");
const description = document.querySelector('meta[name="description"]');
const englishDescription = description.content;
const englishTitle = document.title;
for (const node of translations) {
  node.dataset.en = node.dataset.zh ? node.textContent : node.getAttribute("aria-label");
}

function setLanguage(language) {
  chinese = language === "zh-CN";
  document.documentElement.lang = language;
  document.title = chinese ? "lunar-rs — Rust 中国农历库" : englishTitle;
  description.content = chinese ? "纯 Rust 历法库，提供公农历互转、二十四节气、干支生肖和多历法计算。在线体验并快速接入 lunar-rs。" : englishDescription;
  for (const button of languages) button.setAttribute("aria-pressed", button.dataset.lang === language);
  for (const node of translations) {
    const { zh, zhLabel, en } = node.dataset;
    if (zh) node.textContent = chinese ? zh : en;
    else node.setAttribute("aria-label", chinese ? zhLabel : en);
  }
  for (const link of document.querySelectorAll(".docs")) {
    link.href = "https://github.com/houseme/lunar-rs/blob/main/" + (chinese ? "README_CN.md" : "README.md");
  }
  showDay(selectedDay);
  highlightSection();
}

const preference = "lunar-rs.language";
let language = "en";
try {
  if (localStorage.getItem(preference) === "zh-CN") language = "zh-CN";
} catch { /* Storage can be disabled when opening the site locally. */ }
setLanguage(language);
for (const button of languages) {
  button.onclick = () => {
    setLanguage(button.dataset.lang);
    try { localStorage.setItem(preference, button.dataset.lang); } catch { /* Keep this page usable without storage. */ }
  };
}
