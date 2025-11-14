// https://nuxt.com/docs/api/configuration/nuxt-config
export default defineNuxtConfig({
  devtools: { enabled: true },
  modules: ["@nuxt/ui"],
  tailwindcss: {
    exposeConfig: true,
    config: {
      content: [
        './components/**/*.{vue,js,ts}',
        './layouts/**/*.vue',
        './pages/**/*.vue',
        './composables/**/*.{js,ts}',
        './plugins/**/*.{js,ts}',
        './utils/**/*.{js,ts}',
        './app.{js,ts,vue}',
        './error.{js,ts,vue}',
        './app.config.{js,ts}'
      ]
    }
  }
})
