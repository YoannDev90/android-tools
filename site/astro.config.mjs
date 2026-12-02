import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

export default defineConfig({
  site: 'https://yoanndev90.github.io',
  base: '/android-tools',
  integrations: [
    starlight({
      title: 'android-tools',
      description: 'Fast, scriptable adb tools for Android developers.',
      social: [
        {
          icon: 'github',
          label: 'GitHub',
          href: 'https://github.com/YoannDev90/android-tools',
        },
      ],
      editLink: {
        baseUrl: 'https://github.com/YoannDev90/android-tools/edit/main/site/',
      },
      sidebar: [
        { label: 'Overview', link: '/' },
        { label: 'GitHub Action', link: '/github-action/' },
        { label: 'MCP server', link: '/mcp/' },
        { label: 'Tools', items: [{ autogenerate: { directory: 'tools' } }] },
        { label: 'Comparisons', items: [{ autogenerate: { directory: 'comparisons' } }] },
      ],
    }),
  ],
});
