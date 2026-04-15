/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  darkMode: 'class',
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', 'system-ui', '-apple-system', 'sans-serif'],
      },
      colors: {
        // Dark mode color palette
        dark: {
          50: '#1E293B',
          100: '#1A1F2E',
          200: '#151923',
          300: '#0F121A',
          400: '#0A0D14',
          500: '#05070A',
          600: '#000000',
        },
        // Primary blue (from design system)
        primary: {
          DEFAULT: '#2563EB',
          light: '#3B82F6',
          dark: '#1D4ED8',
          glow: '#60A5FA',
        },
        // CTA orange (from design system)
        accent: {
          DEFAULT: '#F97316',
          light: '#FB923C',
          dark: '#EA580C',
        },
        // Semantic colors for dark mode
        success: {
          DEFAULT: '#10B981',
          light: '#34D399',
          bg: '#064E3B',
        },
        warning: {
          DEFAULT: '#F59E0B',
          light: '#FBBF24',
          bg: '#78350F',
        },
        error: {
          DEFAULT: '#EF4444',
          light: '#F87171',
          bg: '#7F1D1D',
        },
        disabled: {
          DEFAULT: '#4B5563',
          bg: '#374151',
        },
      },
      boxShadow: {
        'glow': '0 0 20px rgba(37, 99, 235, 0.3)',
        'glow-sm': '0 0 10px rgba(37, 99, 235, 0.2)',
        'card': '0 4px 6px -1px rgba(0, 0, 0, 0.3), 0 2px 4px -2px rgba(0, 0, 0, 0.2)',
        'card-hover': '0 10px 15px -3px rgba(0, 0, 0, 0.4), 0 4px 6px -4px rgba(0, 0, 0, 0.3)',
      },
      animation: {
        'pulse-slow': 'pulse 3s cubic-bezier(0.4, 0, 0.6, 1) infinite',
        'fade-in': 'fadeIn 0.2s ease-out',
      },
      keyframes: {
        fadeIn: {
          '0%': { opacity: '0', transform: 'translateY(-4px)' },
          '100%': { opacity: '1', transform: 'translateY(0)' },
        },
      },
    },
  },
  plugins: [],
}