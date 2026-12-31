"use strict";

// Keep the time local and sleep when this tab is in the background.
const clock = document.querySelector("time");
const day = document.querySelector("#date");
const hours = new Intl.DateTimeFormat("ru-RU", {hour: "2-digit", minute: "2-digit"});
const date = new Intl.DateTimeFormat("ru-RU", {weekday: "long", day: "numeric", month: "long"});
let timer;
function refresh() {
  clearTimeout(timer);
  const now = new Date();
  clock.dateTime = now.toISOString();
  clock.textContent = hours.format(now);
  day.textContent = date.format(now);
  if (!document.hidden) {
    timer = setTimeout(refresh, 60000 - (Date.now() % 60000) + 10);
  }
}

refresh();
document.addEventListener("visibilitychange", refresh);
