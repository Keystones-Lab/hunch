# Website screenshots

Renders the real `Dashboard` and `SpotlightWindow` components in a browser, with the Tauri backend replaced by sample data (`mockIPC`). The website uses these screenshots, so they always show the current UI.

1. Start Vite: `npx vite --port 1420`
2. Open one of these pages, at the window size shown:
   - Spotlight, 640×430: `http://localhost:1420/scripts/screenshots/shots.html?view=spotlight&q=how%20do%20I%20fix%20a%20leaking%20sink`
   - Spotlight, keyword search, 640×430: `...shots.html?view=spotlight&q=INV-2291`
   - Dashboard while indexing, 1280×800: `...shots.html?view=dashboard&q=how%20do%20I%20fix%20a%20leaking%20sink`
3. Take a 2× screenshot. Headless Edge works:
   ```bash
   msedge --headless=new --force-device-scale-factor=2 --window-size=640,430 \
     --virtual-time-budget=9000 --screenshot=spot.png "<url>"
   ```
4. Crop, convert to WebP, and copy into the website's `src/assets/screens/`.

More options: `q` can be any query in `shots.tsx`, `tab=Library|Activity|System` opens another page, `settings=1` opens Settings, `onboard=0..3` shows first-run setup, and `progress=0` hides the indexing progress. For the dark theme, emulate `prefers-color-scheme: dark`.

The sample files, results and previews are in `shots.tsx`. Keep them to what the app can really return: for example, it does not transcribe recordings.
