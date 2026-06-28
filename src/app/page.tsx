'use client'
import { useState } from 'react'
export default function Home() {
  const [url, setUrl] = useState('')
  const [result, setResult] = useState<any>(null)
  const [loading, setLoading] = useState(false)
  const analyze = async () => {
    setLoading(true)
    const res = await fetch('/api/analyze', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ url }) })
    const data = await res.json()
    setResult(data)
    setLoading(false)
  }
  return (
    <main className="min-h-screen p-8">
      <div className="max-w-4xl mx-auto">
        <h1 className="text-5xl font-bold mb-2 bg-gradient-to-r from-purple-400 to-pink-600 bg-clip-text text-transparent">BuiltWith</h1>
        <p className="text-gray-400 mb-8">Reveal any site's tech stack</p>
        <div className="flex gap-2 mb-8">
          <input value={url} onChange={e => setUrl(e.target.value)} placeholder="https://example.com" className="flex-1 p-3 rounded-lg bg-white/10 border border-white/20 text-white placeholder-gray-500 focus:outline-none focus:border-purple-500" />
          <button onClick={analyze} disabled={loading} className="px-6 py-3 bg-purple-600 hover:bg-purple-700 rounded-lg font-semibold disabled:opacity-50 transition">{loading ? 'Analyzing...' : 'Analyze'}</button>
        </div>
        {result && (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {result.technologies?.map((t: any, i: number) => (
              <div key={i} className="bg-white/10 backdrop-blur-sm rounded-xl p-4 border border-white/20">
                <div className="flex justify-between items-center mb-2">
                  <span className="font-semibold text-lg">{t.name}</span>
                  <span className="text-xs px-2 py-1 bg-purple-500/30 rounded-full">{t.category}</span>
                </div>
                <div className="w-full bg-white/10 rounded-full h-2">
                  <div className="bg-purple-500 h-2 rounded-full" style={{ width: `${t.confidence * 100}%` }}></div>
                </div>
                <p className="text-xs text-gray-400 mt-1">{(t.confidence * 100).toFixed(0)}% confidence</p>
              </div>
            ))}
          </div>
        )}
      </div>
    </main>
  )
}
