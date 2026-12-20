# r/SideProject
subscribers 945247

## Rules


## Sidebar
r/SideProject is a subreddit for sharing and receiving constructive feedback on side projects.

## Top of month

### [2298, ratio 0.99, 210 comments, flair -, video] I got tired of keyframing phone mockups, so now my hand does the animation
I'm a product designer and I kept losing time animating phone mockups by hand, so I built Motion Mirror.

You move your iPhone and the 3D mockup follows. You can also place a virtual phone in your room and walk around it to record a camera move, or build the animation pose by pose. Pick the phone model, drop in your screen recording and export right on the iPhone. There's also a Mac app (Studio) if you want to keep editing there.

It's free to create and export (1080p with a watermark). Pro is a one-time purchase of $19.99, no subscription, and unlocks 4K, transparent backgrounds and every model, including iPhone Duo.

It launched today and I'd love honest feedback on what's missing or confusing.

[https://apps.apple.com/app/id6808702914](https://apps.apple.com/app/id6808702914)
Top comments:
  - [196] respect for the one-time payment instead of a sub 🫶
  - [57] That's legit a unique idea. I'm saving it in case I need it.
  - [22] Very cool. As much as I don’t want to pay $20, I download it in case I need it in the future. 
  - [18] Animating by hand, but literally. Somewhere an After Effects plugin dev just felt a chill.

### [1486, ratio 0.99, 186 comments, flair -, video] I made a site for finding new music that maps out Spotify’s genres as a star map (all 6,291 of them)
Genres are grouped by how they sound, and you can zoom into any of them to see which genres it overlaps with and what artists they share. Built on Glenn McDonald's [Every Noise at Once](https://everynoise.com/) data.

It’s free, and there’s no login required.

Check it out here: [https://skyofsound.com](https://skyofsound.com)

**Edit:** thanks for all the love and feedback! I'm working on a lot of suggested features (bookmarks, your own listening history on the map, similar artists). Follow [@skyofsound](https://www.instagram.com/skyofsound/) on Instagram for updates.
Top comments:
  - [36] Great!! 💪 Improvements I would add: 1. Make them spheres instead of circles. That way you can represent how genres have their own orbits and how they are arranged based on their proximity to other genres. 2. ⏪️ &amp; ⏩️ 3. Allow the user to link their account or add those songs directly to their Sp
  - [9] I love it. Any thoughts on a feature to help discover songs you like?
  - [8] Really nice, especially the visual representation, how did you achieve this?
  - [8] Holy shit this is amazing 
  - [7] this is such a fun way to find music. would love a 'surprise me' button that drops you somewhere random
  - [5] Wow, this is such an amazing app! I have discovered real music I've never heard before thanks to you and I'm enjoying it!

### [1446, ratio 0.99, 196 comments, flair -, video] I built a tiny 3D graphics engine for my ios app
A couple of weeks ago, I posted in one of the subreddits about the exercise animations I'd been working on, and shared a similar post on Twitter. Both posts took off (not hundreds of thousands of likes or anything, but pretty big for technical posts). Since people seemed to enjoy it, I figured why not push this further in my app?

Last time it was just a rough prototype for exercises — a way to build tiny (1–3 KB) 3D animations that still felt natural, with solid biomechanics, while staying charming and approachable instead of those overused GIFs of jacked anatomical dudes.

This time I wanted to see how far I could push these stickmen and how complex the scenes could get. I experimented with different shaders, real-time procedural generation, and different themes for the exercises  and people loved it.



**Some technical details**

The core concept is a procedural, parametric 3D engine:

\- **No stored meshes** \- only primitive parameters. Geometry is generated at runtime and rendered via GPU instancing.

\- **No textures or images** \- the entire look is driven by shaders and math.

\- **A lightweight physics system** `handling object interactions, collisions, outlines, and different material behaviors.`

\- **Tight binary packing** (RXB6 + DEFLATE).

\- Plus a bunch of other under-the-hood details I won't bore you with here.

**Result**: basic exercises are **0.5–3 KB**, and rich event scenes are **5–8 KB**.



To get ahead of performance questions: only one canvas is ever rendered at a time. A single scene uses around 1–3% CPU and 10–20% GPU (tested on my iPhone 13).

`Of course, this isn't a full-blown engine, definitely not meant to be compared to Unreal, Godot, or Unity. It's just a small, purpose-built engine for a single app so I can make as many exercises as I need and fit, say, 500 of them into 500–800 KB.`

The event scenes are still a work in progress, along with a ton of other things. But you can already try out the exercises if you're curious: [https://apps.apple.com/app/gym-workout-tracker-repio/id6798664773](https://apps.apple.com/app/gym-workout-tracker-repio/id6798664773)

`Thanks for reading!`
Top comments:
  - [95] As a game rendering engine programmer and user of Hevy this is absolutely fantastic! Great work! 
  - [32] i like how uniform everything looks. Very clean
  - [18] $60 for this.. naah fam thanks
  - [12] This is awesome. I'm gonna try it out. Idk how complicated it'd be to implement, but I wonder if it's possible to show/highlight the muscle groups activated in each exercise? That would definitely need more work I imagine, but could be a helpful 2.0 😁 Regardless, this is quite cool.

### [1247, ratio 0.99, 145 comments, flair -, video] I turned my Windows desktop into an aquarium where memory-hungry apps can become whales
I built PC Aquarium, a live wallpaper for Windows 10 and 11. It groups each app's processes into one fish. The more RAM the app uses, the bigger its fish gets. A code editor using 3 GB, for example, can show up as a humpback whale.



CPU usage controls how fast the fish swim. The little flags on the bubbles show which countries an app is connecting to. Hover over a fish to see the app behind it and its live stats.



A few things to know before you run it. It makes no network requests, and it is a single exe with no installer. The exe is not code-signed, so SmartScreen will warn you once. As a wallpaper it uses about 470 MB of memory and 6% of one CPU core on integrated graphics, and I have only tested wallpaper mode on Windows 11.



The pictures and clips on the GitHub page use the built-in demo mode. PC Aquarium is open source and written in Rust. If you try it, I'd love to hear which app turns out to be the biggest fish in your tank.



Source code and Windows download: [https://github.com/ahmtsahin/pc-aquarium](https://github.com/ahmtsahin/pc-aquarium)
Top comments:
  - [127] Most memory-hungry app: the aquarium
  - [38] I was originally just looking for a retro 90s aquarium screensaver, but this is absolute gold! Should have given the name fish tank system manager...
  - [18] It always amazes me how smart some people are. Super cool! 
  - [15] This is awesome man
  - [9] Sick idea man! 
  - [6] This is soo cool. I like this 👌. Very creative Idea 

### [1204, ratio 0.98, 151 comments, flair -, video] I dislike how loose American food regulations are, so I built a site to flag if a food item contains ingredients / additives that are banned or restricted in Europe (BannedWhere)
American food regulations are way too f\*cking loose. We allow additives that are outright not allowed in other countries in food. We spend the most on healthcare, drink/smoke less than EU residents, yet our mortality is higher.

Built [BannedWhere.com](http://BannedWhere.com) to scan barcodes to quickly see if a food item contains banned or restricted additives or ingredients. Completely free, no download, happy Thanksgiving and stay healthy

### [1140, ratio 0.98, 264 comments, flair -, video] I made a visual Browser because I got sick of tabs
***Edit: I'm overwhelmed by the incredible feedback and discussion so far. Thank you all for your support. To ensure we keep the discussion open, join*** r/CanvasBrowser.   
  
I’ve been working on canvas-like UIs for work and decided to try the same approach to browsing the internet. After a few months of working on this I'm sharing [https://canvasbrowser.io](https://canvasbrowser.io/) for testing (only for macOS 15 currently).

This is a side project, so I have no financial interest. I just think this might be a better UX for researching and taking notes (maybe easier to adapt if you are used to design tools like Figma/Paper/MagicPath, etc).

You can:

* **⌘T** to open URL or search 
* **⌘L** to replace URL
* **⌘D** to bookmark URL
* **⇧⌘C** to copy current URL

You can also:

* Hit `SPACE` while hovering a frame to enter “Focus mode”
* Click and hold (for 0.5s) an image or link to create a new frame
* `Option+click` to open a link in a new frame next to its source

If you find a bug (or many) please think twice before shouting at your Mac and reach out instead. I’ll be right here! 

I’d love to hear what you think, good or bad!

Try it: [https://canvasbrowser.io](https://canvasbrowser.io/)

### [1123, ratio 0.97, 179 comments, flair -, video] My girlfriend makes art, I build websites. We started something together.
My girlfriend and I recently started a little side project called Shells. She makes hand-sculpted textured art under the name Clara and I handle the website, branding and marketing.

We just launched our first piece, Coastal Escape. It's a 16 x 12 inch handmade canvas and there's only one original available, no prints or reproductions.

We're still figuring things out as we go, but it's been really fun building something together.

If you like what we're doing, even a follow or a like on Instagram would help us a lot :) [@shells.originals](https://www.instagram.com/shells.originals/)

You can check out the artwork and order the original here: [seashore.surf](https://seashore.surf)

Would love to hear what you guys think of the website and the idea!  
btw the lag is in the video not on the site....try it out if you'd like to test ;)

Edit: It would really help our growth if you could just visit our instagram profile once😁 and Thanks for soo manyyy upvotes! Taking notes from the comments and will work on them🫡
Edit 2: have updated the site and remove AI slop text! Please visit to check it out😁

### [1103, ratio 0.99, 178 comments, flair -, video] I built an app that compares Waymo, Uber, Lyft, and taxi prices for the same trip: Waymo was $26, UberX $46.74
In my city there are now 7 different ride apps between rideshare and autonomous vehicle services. They vary wildly in price, service hours, and service region, and opening them all to compare is a huge hassle. So I built an 8th app that compares them all in one place.

[Paxi](https://paxi.fyi) signs in to the ride apps you already use and shows all their prices for a trip in one list, sorted by price and arrival time. It covers Uber, Lyft, Waymo, Tesla Robotaxi, Zoox, and a few taxi apps (Curb, Flywheel, Alto in LA). You can book from it with a tap, or jump into the provider's app to book.

The video is a real quote, Santa Monica Pier → Hollywood:

* Waymo: $26.00
* UberX: $46.74
* Lyft: $53.99
* Curb taxi: $55.53
* Alto: \~$111.84

As you can see, Waymo was the cheapest by $18.91, but it'd also take 22 mins longer (probably because Waymo is currently not taking freeways).

Some things that were harder than expected:

* None of these services has a public price API, so Paxi asks each one for a quote with your own account, the same way its app does.
* Every provider signs in differently (passwords, texted codes, Google, CAPTCHAs), so linking accounts was most of the work.
* Sign-ins stay encrypted in the iPhone's Keychain, aren't synced to iCloud, and each one is sent only to its own service.

It's free, iPhone-only, US-only. I'd love feedback, especially on what would make you open this instead of your usual ride app.

[https://apps.apple.com/app/apple-store/id6797929333](https://apps.apple.com/app/apple-store/id6797929333?pt=129261666&amp;ct=reddit-sideproject&amp;mt=8)

### [999, ratio 0.95, 137 comments, flair -, video] A small device that takes over any Windows PC in 10 seconds and hands full control to an AI (including OpenAI's new Skydive)
Edit: here's the repo for anyone who might find it useful: [https://github.com/TKasperczyk/jarvis-arc](https://github.com/TKasperczyk/jarvis-arc)

**TL;DR:** I made a small ESP32 badge that I can plug into any unlocked Windows PC and give my AI full voice and desktop control in around 10 seconds. It doesn't need admin rights, doesn't download or install anything, and can work even behind a strict firewall because the badge brings its own LTE + WireGuard uplink over USB. It also supports OpenAI's new Skydive mode, even though it's officially available only on macOS and in the US. You can see it in action in the second part of the video. The clip is one continuous take with no cuts or speed-ups.

# How the overtake system works

The hardware is a Waveshare ESP32-S3-Touch-LCD-1.85B. I wanted something small I can plug into a Windows laptop without installing any software, needing admin access or using the laptop's Wi-Fi.

When I'm away from home Wi-Fi, the badge connects to my phone over Bluetooth, which triggers a Samsung Modes &amp; Routines rule to turn Mobile Hotspot on automatically. The badge joins the hotspot and brings up a WireGuard tunnel through a Hetzner VPS back to my home Linux PC.

When I tell the AI to overtake the laptop, the ESP32 presents itself as a USB keyboard + serial port (much like the infamous [BadUSB](https://en.wikipedia.org/wiki/BadUSB) device). It hits Win+R, types a short PowerShell one-liner and pushes the helper script over USB serial into a visible console window. Nothing is downloaded from the internet and no EXE gets dropped on disk - pulling the cable or hitting Ctrl+C kills the session right away.

In normal mode, it sends binary screen diffs over USB serial, so it works even on a completely offline or heavily firewalled PC. If the laptop allows outbound WebSockets, it upgrades to a live 15 fps stream through my relay. My home PC then re-encodes that stream into H.264 for Skydive.

# Getting OpenAI Skydive to work on Windows from outside the US

Skydive came out two days ago locked to Apple Silicon Macs (macOS 26+) and US IPs. Since I live in Poland and wanted it on Windows, I grabbed the macOS binary from OpenAI's update feed and disassembled it to see how it talks to the backend.

Surprisingly, there's no Apple hardware attestation or anti-bot lock-in at all. It just authenticates with a regular ChatGPT/Codex OAuth token and opens a live WebRTC connection (desktop video + mic audio in, mouse/keyboard commands back).

Ev

### [906, ratio 0.93, 164 comments, flair -, video] I got bored of calculator apps looking the same
Hey everyone!

I feel like every calculator app looks the same, and honestly, they're pretty boring. So I decided to build my own with a bit more personality.

It's called Calc Chaos. It's a simple everyday calculator, and the main idea was to make something more playful and visually different.

During development, I shared it in a few UX groups and got lots of feedback. It's now officially out on Google Play, so I wanted to share the finished app here too!

Happy to hear what you think!

[https://play.google.com/store/apps/details?id=com.lombicstudio.calculator](https://play.google.com/store/apps/details?id=com.lombicstudio.calculator)

### [870, ratio 0.85, 156 comments, flair -, video] I spent way too long making prayer beads on a phone feel real
My mother prays with a tasbeeh (Muslim prayer beads) every day, so I built her one for her phone. Not a button and a number: a strand of beads you pull one at a time with your thumb. Each one clacks as it lands, a marker passes every 33, and the hundredth is the big bead at the end.

Getting the beads to feel real took far longer than everything else put together, but that was the whole point.

It's called Daana, free on iPhone and Android, no ads, no account, works offline and collects no data. It launched on 20 Nov and has charted on the App Store in 10 countries, which I really didn't expect.

Next up: more prayers, new strands of beads and more natural sounds. If you try it, I'd love to know what feels off.

[https://www.daana.one/r](https://www.daana.one/r)

Edit: thank you all, I never expected this 🙏 Your response gave me the push to launch Daana on Product Hunt today, my first launch: https://www.producthunt.com/posts/daana. I'd love to hear what you think there too.

### [867, ratio 0.99, 107 comments, flair -, video] Side project turned into a full game: your phone becomes a light gun for your TV
Hi everyone! This started as a small experiment and became something I'm really proud of.

**Surge Point** is a co-op arcade shooter you play on any smart TV with your phone (iPhone or Android). Point the phone at the screen to aim, tilt it down to duck behind cover. A second phone joins as player 2.

It launched this week. I'd love honest feedback on the idea and on the first few minutes: is it clear what to do?

iPhone: [https://apps.apple.com/app/id6829720968](https://apps.apple.com/app/id6829720968)

Android: [https://play.google.com/store/apps/details?id=com.mindblows.rivetriot](https://play.google.com/store/apps/details?id=com.mindblows.rivetriot)

More clips and dev updates in r/SurgePoint

**\*\* UPDATE \*\***

You guys are awesome!

I never expected so much enthusiasm and its really heart warming ❤️

**Please take a moment to rate the game on the App Store / Google Play** 🙏🏻

This will help it skyrocket through the charts, and will allow me to keep improving it and grow its community.

Thank you!

### [788, ratio 0.98, 123 comments, flair -, video] I built an app that turns your photos into snow globes you can gift to people
Hey r/SideProject!

I'm currently living abroad and my family's in Germany. I wanted to send them something for Christmas, and snow globes are kind of a German Christmas classic. So I built Kugel - an app that lets me do just that; just digitally.

The app is simple: You take a photo of anything (your dog, your friends, your coffee mug) and it becomes a 3D snow globe. Shake your phone and it snows.

I tried re-creating the feeling of a physical snow globe as close as possible:
- tilting/shaking moves the snow particles
- haptic feedback on all interactions
- tilt to change perspective

Furthermore, the part I like most: you can gift globes to your friends by sending them a link. Your friend opens it, wipes the frost off the glass and it's theirs. They don't need the app for that, it opens as an App Clip!

Pricing: your first globe is free (just submitted an update to App Store to bump the limit up but it's still in review) and sending is always free. A one-time unlock (no subscription) gives you unlimited globes and also home screen widgets.

https://apps.apple.com/app/apple-store/id6837043575?pt=127977684&amp;ct=reddit_iosapps&amp;mt=8

I'd love to hear your thoughts on it!

### [725, ratio 0.98, 88 comments, flair -, video] We made a deck that blocks your hand from anyone peeking!
I’m Luka. My friends Connor and Josh and I are three high schoolers behind this deck. We wanted a deck that makes it harder for the person next to you to catch a glimpse of your hand (unintentional or not), without changing how you hold your cards. So we took inspiration from those phone privacy screen protectors. This is a quick clip of one of our cards. We've got a very nice sleek design (in my opinion) with gold and silver foiling on the front and backs of the cards, with gold edge gilding on the sides, all in a waterproof PVC card that bends just like a regular card.

We’ve been working on this deck for two years. In that time, we’ve redesigned the cards several times, gone through multiple rebrands, and worked with professional artists to illustrate the card faces. The privacy feature was only half the project: we wanted the art to make this a deck we’d want to play with even without it.

We would love to hear thoughts on our product! Please drop your feedback below, no matter if it is negative or positive.

We’re getting ready for our Kickstarter launch on December 20th.

If you want a launch discount, sign up free at [https://blackacecards.com/](https://blackacecards.com/) and we’ll email you a link for 10% off the collector's edition reward on launch day.

### [685, ratio 0.99, 138 comments, flair -, video] Now you can run MacOS apps on Windows!
WSM (Windows Subsystem for macOS) is finally here!

Think of it as something similar to WSL, but for running macOS applications on Windows.

The idea is to make everything as simple as possible. Install WSM, download a macOS app, import it and launch it directly from Windows. No manual macOS installation, complicated VM configuration or switching between operating systems.

Everything runs locally on your PC, with an optimized macOS runtime working in the background with GPU Acceleration, shared file access and an integrated app library.

You don’t really have to interact with macOS itself. Just open the apps you want to use.

This is the first public release, and there’s still plenty of room for improvements. Feel free to give it a try and share your thoughts!

GitHub: https://github.com/mxhm11cr/WSM 

### [626, ratio 0.98, 178 comments, flair -, video] I built an app that lets you use your iPhone with a SIM installed in another Android phone
***Hey everyone! Quick update for those following along: we just officially launched LineFerry on Product Hunt today! Would love to hear your thoughts and feedback in the launch discussion:*** [***https://www.producthunt.com/posts/lineferry***](https://www.producthunt.com/posts/lineferry)

**Update (Nov 2026): remote access is live.** You can now leave your SIM at home and use your number on mobile data or any Wi-Fi, with the Bundle plan (or Anywhere as an add-on for Lifetime owners). It goes through an end-to-end encrypted relay, so we can't hear your calls or read your texts. What works away from home depends on the country of your SIM; the app shows the rule for your gateway before you buy. Details: [https://lineferry.com/docs/away-from-home/](https://lineferry.com/docs/away-from-home/)

Also new since launch, thanks to your feedback:

\- Fixes for Xiaomi/Redmi phones getting stuck during setup

\- Android 11 and 12 now work without root (experimental)

\- Rooted phones can download the Magisk module directly from the website

\- Dual SIM: choose which SIM to use

This started from a problem I found pretty interesting.  
Some people carry two phones every day, even though they’d rather just use their iPhone. Sometimes their main number is on an Android or they simply don’t want to move their SIM.  
So I started building LineFerry.  
The idea is pretty simple: keep your SIM inside an Android phone, and use your iPhone to make and receive calls and SMS.

It took quite a bit of work to get the call audio working properly in both directions, integrate with native iOS call handling, and make the Android phone act as a gateway.  
It now supports:  
Incoming and outgoing cellular calls  
Two-way call audio  
Receiving and replying to SMS  
Call history, contacts and native iOS call handling  
Android gateway setup using root or no-root on supported devices

The app is now live on the App Store.

**Remote connectivity is now live (see the update above).**  
I’d genuinely love feedback, especially on the onboarding and setup process. Compatibility his also something I’m still working to improve.

App: [https://apps.apple.com/eg/app/lineferry-sim-gateway/id6834129074](https://apps.apple.com/eg/app/lineferry-sim-gateway/id6834129074)  
Website: [https://lineferry.com/](https://lineferry.com/)

Also, since some people joined the waitlist before launch, I made a 50% discount available on basic plan with code **WAITLIST50** for anyone who wants to give it a try.

Hap

### [602, ratio 0.98, 124 comments, flair -, self] I built an app for exactly one user, my teenage daughter. She now sleeps 20 minutes longer, and it's free for everyone
I've shipped a few apps before, mostly hoping they'd make me money. The one I'd actually call a success is a free app I built for exactly one user: my teenage daughter.

**The problem**

She wakes up almost 2 hours before school and still ends up running around stressed every morning. It's not oversleeping. She just can't tell how long hair, clothes, make-up and breakfast will take, or when it's fine to relax and when she needs to hurry.

**What failed first**

My first instinct was to manage her mornings myself. I dropped that fast, it would just make her depend on me.

Then we tried planning on paper the night before: tasks, how long each one takes, when to start each one. It worked for exactly 2 days. On day 3 she said "I learned, I don't need it anymore." The planning was boring and took too long, and if I'd pushed it she'd have felt punished for how she is.

So the real job was to make evening planning take a minute instead of twenty, and to make her actually want to do it.

**What I built**

Unrush, a morning routine planner. It works backwards from when she has to leave and tells her when to wake up. It reuses yesterday's tasks, sets a real phone alarm for each one, and puts a couple of minutes of buffer between them so one slow task doesn't wreck the rest. If washing her hair keeps taking longer than planned, it suggests a new estimate. There are streaks and a little animated character she unlocks accessories for.

4 days of work. React Native, with Claude Code doing most of the coding.

**What happened**

After a week on TestFlight her mornings were calm, she opened the app without me reminding her, and it turned out she can wake up 20 minutes later.

That was already the win. Then I wrote about it on r/ClaudeAI and the [post](https://www.reddit.com/r/ClaudeAI/comments/1xchfsi/my_daughters_mornings_were_chaos_so_i_built_her_a/) got 179k views , 122 upvotes, 315 comments, and people asking to build Android version.

It's now on iOS and Android. Free, no ads, no account, no email, no tricks to get money later. I'd like other kids (and adults, plenty of us have this problem too) to have easier mornings.

iOS: [https://apps.apple.com/us/app/unrush-morning-routine-timer/id6821789715](https://apps.apple.com/us/app/unrush-morning-routine-timer/id6821789715) 

Android: [https://play.google.com/store/apps/details?id=com.resonancelogic.unrush](https://play.google.com/store/apps/details?id=com.resonancelogic.unrush)

Honest feedback on the app is very welcom

### [588, ratio 0.92, 135 comments, flair -, video] I got tired of progress photos that all look the same, so I made an app that turns 4 phone photos into a 3D model of your body
**Important update:** full-body scan issues are fixed. Please update from the App Store.

I've been taking progress photos for a while and honestly I couldn't tell if my body changed or the lighting was just better that day.

**How it works:** you lean the phone against a wall or something, step back, and turn around once. The app takes 4 angles from that (**your face gets blurred on the phone, before anything is uploaded**) and after a couple of minutes there's a 3D model you can rotate. If you scan again some weeks later it puts the two on top of each other and morphs from one to the other, which is what the video shows.

Stack is React Native + Three.js for the 3D. iPhone only for now, Android is in the works.

I'm basically the only one who has tested the scan step, so I don't know if it makes sense to other people. If you try it and get stuck somewhere please tell me where, good or bad.

(English is not my first language, sorry if some parts read weird.)

[https://apps.apple.com/app/id6826720650](https://apps.apple.com/app/id6826720650)

edit:  the two bodies in the video are demo scans, not me.

edit 2: more on how it works, plus an Android waitlist:  
[https://vilog.hangilsoft.com/?lang=en](https://vilog.hangilsoft.com/?lang=en)

### [586, ratio 0.99, 56 comments, flair -, video] Local, open source app that lets you search your files by describing them
I've been building Mesa, a desktop app (Windows/macOS/Linux) that lets you find any of your files (documents, images, video, audio, code) by describing them.

It's fully free and open source, I just hope the community finds it useful and would appreciate any feedback to improve it!

It runs EmbeddingGemma 2 locally through llama.cpp (Vulkan, Metal, or CPU when there's no GPU). Some features I find neat that separate it from other EmbeddingGemma 2 apps I've seen so far:

* It automatically turns natural language like "photos from last year" into filters
* It includes OCR on every OS, so you can also search images by text that's in them
* It also lets you drop in files in addition to searching by text. E.g. drop in an audio file to find its corresponding video

GitHub: [https://github.com/biantsh/mesa](https://github.com/biantsh/mesa)

Again, I would appreciate any feedback from the community!

### [535, ratio 0.98, 124 comments, flair -, video] I got tired of staring at identical yellow folders in Windows 11, so I built Cromaleta – free, open-source, 100% offline
Most folder icon tools I tried on Windows either looked stuck in 2008, had paywalls, or felt sketchy to run. So I built Cromaleta:)

* 48 tactile folder models (code, vinyl, clapperboard, cassette, parcel, terminal, etc.) + 364 symbols
* Quick styled folder creation (`Ctrl+N`)
* 100% offline, no accounts, no ads, zero telemetry
* Keeps a local history so you can undo any folder back to its exact original icon in one click

Just got approved on the microsoft store (Finally not SmartScreen :'D), and the full source + portable ZIP are on GitHub:

* Microsoft Store: [https://apps.microsoft.com/detail/9P7XBX272WJV](https://apps.microsoft.com/detail/9P7XBX272WJV)
* GitHub: [https://github.com/sleepyyhctrr/cromaleta](https://github.com/sleepyyhctrr/cromaleta)

Would genuinely love honest feedback on what's missing or rough around the edges. Thanks! :D
