import type { Metadata } from 'next'
import './globals.css'
export const metadata: Metadata = { title: 'BuiltWith - Tech Stack Detection', description: 'Reveal any site\'s tech stack' }
export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (<html lang="en"><body className="antialiased">{children}</body></html>)
}
