<div align="center">

<img src="docs/pets.png" width="320" alt="A grey cat frowning and saying youtube.com? Really? beside a happy dog saying Done! +25 XP" />

# Nudge

**A cat or dog that lives on your desktop and keeps you focused.**

[**Download Nudge for Windows**](https://github.com/Rohit-1123/Nudge/releases/latest/download/Nudge-Setup.exe)

Free. No account. Your data stays on your computer.

</div>

## What it does

You start a timer and get to work. Your companion sits in the corner and watches.

If you open YouTube, Instagram, a game or anything else on your list, it frowns, stretches its paw across the screen and closes it. When the timer ends, it celebrates and you take a break. Each mood has its own little tune, which you can turn down or off.

![The Nudge dashboard with a running timer, today's progress and recent activity](docs/dashboard.png)

- **Focus timer.** 25-minute sessions, deep work, breaks, or any length you like. In the flow? Add five minutes. If you forget you paused, your companion reminds you, and it can check you’re still there.
- **Distraction blocking.** You choose the websites and apps. Nothing is blocked outside a session.
- **Five more minutes.** Really need that video? Click **Give me 5 minutes** when the paw appears. You get one per session, or as many as you allow. It’s also in the Nudge icon’s menu by the clock.
- **Background sounds.** Rain, waves or soft noise while you focus. Off unless you want it.
- **Tasks.** Write down what you're working on and see how long it really took.
- **Progress.** Daily goals, streaks and charts of your week. Missing one day doesn't break your streak. On Sunday evening your companion shows you how the week went.
- **Rewards.** Your companion levels up and earns a scarf, glasses, headphones and more.

![Choosing between the cat and the dog, their colours and accessories](docs/companion.png)

## Install

1. [Download Nudge-Setup.exe](https://github.com/Rohit-1123/Nudge/releases/latest/download/Nudge-Setup.exe) and open it.
2. If Windows says it protected your PC, click **More info**, then **Run anyway**. This appears because Nudge is new and doesn't have a paid certificate.
3. Follow the installer. Nudge opens when you finish.

It works on Windows 10 and 11, and keeps itself up to date.

## Set up website blocking

Apps are blocked without any setup. For websites, your browser needs the Nudge extension. You do this once, and it works in Chrome, Edge, Brave and similar browsers, but not Firefox. You can block Firefox itself: add `firefox.exe` under **Blocked apps**.

Nudge walks you through this the first time you open it. To do it later:

1. In Nudge, open **Settings**, then **Blocking**. Click **Add common sites**, or type your own.
2. Under **Connect your browser**, copy the address for your browser and paste it into the browser's address bar.
3. Turn on **Developer mode** on that page, and leave it on. Without it, the browser switches the extension off.
4. Click **Load unpacked**, paste the folder Nudge gives you, and choose **Select Folder**.

Nudge says **1 browser connected** when it's ready.

## Choose how strict it is

| Mode | When you open a distraction |
| --- | --- |
| Gentle | Your companion complains, and nothing closes |
| Normal | The paw reaches over and closes it, unless you ask for five minutes |
| Strict | It closes at once. Pausing, stopping, quitting or loosening a rule takes 10 seconds, so you can change your mind |

## Questions

**A website still opens. Why?**
Check that a focus session is running, that the site is on your list, and that **Settings, Blocking** says your browser is connected. Each browser needs the extension; your companion tells you when you open one it can’t see. Private windows need one more step: open the extension's details in your browser and allow it in Incognito.

**Could I lose work when it closes an app?**
Nudge asks the app to close, just like clicking its X, so you still get the chance to save.

**What does it know about me?**
It doesn't record your screen, your typing or the pages you visit. If you turn on **Ask if I’m still there**, it checks how long ago you last touched the mouse or keyboard, and nothing more. When it blocks something, it notes which item on your list it was and when. The only thing it does online is check for updates, and you can turn that off.

**How do I move to a new computer?**
Under **Settings, Privacy and data**, click **Export as JSON**. On the new computer, click **Restore an export** in the same place and pick that file. It replaces what's there, then connect your browser again.

**How do I move, hide or quit it?**
Drag your companion anywhere. Right-click it for the menu, or use the Nudge icon by the clock.

---

Want to build or change Nudge? See the [development guide](docs/DEVELOPMENT.md).
