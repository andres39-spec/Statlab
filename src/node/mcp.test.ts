// @vitest-environment node
// `statlab mcp` as an AI app sees it: the official MCP client from the SDK talks to the server
// in memory, line by line as it would on standard input and output.
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import type { Transport } from '@modelcontextprotocol/sdk/shared/transport.js'
import type { JSONRPCMessage } from '@modelcontextprotocol/sdk/types.js'
import { describe, expect, it, vi } from 'vitest'
import { parseProject } from '../files/project'
import { runFileCommand, type CliIo } from './cli'
import { CLI_VERSION } from './cliVersion'
import { MCP_VERSIONS, mcpServer, serveMcp } from './mcp'

const CSV = 'Diameter,Shift\n25.012,A\n24.998,B\n25.004,A\n25.021,B\n24.990,A\n'
const DESCRIPTIVE = { command: 'stat.basic.descriptive', settings: { columns: ['Diameter'] } }

interface Fake extends CliIo {
  files: Map<string, Uint8Array<ArrayBufferLike>>
  sent: string[]
  logged: string[]
}

function fakeIo(files: Record<string, string> = {}, overrides: Partial<CliIo> = {}): Fake {
  const stored = new Map<string, Uint8Array<ArrayBufferLike>>(Object.entries(files).map(([name, text]) => [`/work/${name}`, new TextEncoder().encode(text)]))
  const io: Fake = {
    files: stored,
    sent: [],
    logged: [],
    cwd: '/work',
    env: { STATLAB_CACHE: '/cache' },
    locale: 'en-US',
    build: 'test',
    now: () => new Date('2026-12-03T12:00:00Z'),
    readFile: async (path) => {
      const data = stored.get(path)
      if (!data) throw new Error(`ENOENT: no such file or directory, open '${path}'`)
      return data
    },
    writeFile: async (path, data) => {
      stored.set(path, typeof data === 'string' ? new TextEncoder().encode(data) : data)
    },
    out: (line) => io.sent.push(line),
    err: (line) => io.logged.push(line),
    input: async function* () {},
    python: {
      missing: () => [],
      download: async () => {},
      start: async () => ({ run: async () => ({ value: null, stdout: '' }) }),
    },
    ...overrides,
  }
  return io
}

/** The SDK's client, connected to a server made with this io. */
async function connect(io: Fake) {
  let deliver: ((message: JSONRPCMessage) => void) | undefined
  const out = io.out
  io.out = (line) => {
    out(line)
    queueMicrotask(() => deliver?.(JSON.parse(line) as JSONRPCMessage))
  }
  const server = mcpServer({ io, lang: 'en', run: runFileCommand })
  const transport: Transport = {
    start: async () => {
      deliver = (message) => transport.onmessage?.(message)
    },
    send: async (message) => {
      void server.receive(JSON.stringify(message))
    },
    close: async () => transport.onclose?.(),
  }
  const client = new Client({ name: 'test', version: '1.0.0' })
  await client.connect(transport)
  return { client, server }
}

const textOf = (result: Awaited<ReturnType<Client['callTool']>>) => (result.content as { type: string; text: string }[]).map((part) => part.text).join('\n')

describe('statlab mcp', () => {
  it('introduces itself and its tools to an MCP client', async () => {
    const { client } = await connect(fakeIo())
    expect(client.getServerVersion()).toMatchObject({ name: 'statlab', version: CLI_VERSION })
    expect(client.getServerCapabilities()).toEqual({ tools: { listChanged: false } })
    expect(client.getInstructions()).toContain('get_guide')
    const { tools } = await client.listTools()
    expect(tools.map((tool) => tool.name)).toEqual(['get_guide', 'describe_data', 'check_recipe', 'run_recipe'])
    const run = tools.find((tool) => tool.name === 'run_recipe')
    expect(run?.inputSchema.required).toEqual(['outputs'])
    expect(run?.description).toContain('Relative paths are from /work')
    expect(run?.annotations).toMatchObject({ readOnlyHint: false, destructiveHint: true })
  })

  it('agrees on the protocol version the client asks for, or offers its newest', async () => {
    const io = fakeIo()
    const server = mcpServer({ io, lang: 'en', run: runFileCommand })
    await server.receive(JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'initialize', params: { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'x', version: '1' } } }))
    await server.receive(JSON.stringify({ jsonrpc: '2.0', id: 2, method: 'initialize', params: { protocolVersion: '2099-01-01', capabilities: {}, clientInfo: { name: 'x', version: '1' } } }))
    expect(io.sent.map((line) => JSON.parse(line).result.protocolVersion)).toEqual(['2025-06-18', MCP_VERSIONS[0]])
  })

  it('answers what it does not know with JSON-RPC errors, and ignores notifications', async () => {
    const io = fakeIo()
    const server = mcpServer({ io, lang: 'en', run: runFileCommand })
    await server.receive('{ not json')
    await server.receive(JSON.stringify({ jsonrpc: '2.0', id: 3, method: 'resources/list' }))
    await server.receive(JSON.stringify({ jsonrpc: '2.0', id: 4, method: 'tools/call', params: { name: 'plot', arguments: {} } }))
    await server.receive(JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' }))
    await server.receive(JSON.stringify({ jsonrpc: '2.0', id: 5, method: 'ping' }))
    expect(io.sent.map((line) => JSON.parse(line))).toEqual([
      { jsonrpc: '2.0', id: null, error: { code: -32700, message: 'Parse error' } },
      { jsonrpc: '2.0', id: 3, error: { code: -32601, message: 'Method not found: resources/list' } },
      { jsonrpc: '2.0', id: 4, error: { code: -32602, message: 'Unknown tool: plot' } },
      { jsonrpc: '2.0', id: 5, result: {} },
    ])
  })

  it('gives the guide, with a data file’s columns when asked', async () => {
    const { client } = await connect(fakeIo({ 'lot.csv': CSV }))
    const guide = textOf(await client.callTool({ name: 'get_guide', arguments: { data_file: 'lot.csv' } }))
    expect(guide).toContain('statlab-recipe')
    expect(guide).toContain('`Diameter`: numeric; 5 values, 0 missing')
    const es = textOf(await client.callTool({ name: 'get_guide', arguments: { lang: 'es' } }))
    expect(es.startsWith('# StatLab para asistentes de IA')).toBe(true)
  })

  it('describes a data file by its columns and statistics, without its values', async () => {
    const { client } = await connect(fakeIo({ 'lot.csv': CSV }))
    const text = textOf(await client.callTool({ name: 'describe_data', arguments: { data_file: 'lot.csv' } }))
    expect(text).toBe(
      [
        'lot.csv: 5 rows',
        '- `Diameter`: numeric; 5 values, 0 missing; mean 25.005, standard deviation 0.0120416, minimum 24.99, maximum 25.021',
        '- `Shift`: text; 5 values, 0 missing; 2 distinct values',
      ].join('\n'),
    )
    const missing = await client.callTool({ name: 'describe_data', arguments: { data_file: 'nope.csv' } })
    expect(missing.isError).toBe(true)
    expect(textOf(missing)).toMatch(/^StatLab couldn’t read “nope.csv”/)
  })

  it('checks a recipe given as an object or as text, against a data file or the data it brings', async () => {
    const { client } = await connect(fakeIo({ 'lot.csv': CSV }))
    const ready = await client.callTool({ name: 'check_recipe', arguments: { recipe: { steps: [DESCRIPTIVE] }, data_file: 'lot.csv' } })
    expect(ready.isError).toBeFalsy()
    expect(textOf(ready)).toContain('  ✓ 1. Descriptive statistics: Diameter')

    const own = { name: 'Lathe 3', data: { columns: [{ name: 'Width', type: 'numeric', values: [1, 2, 3] }] }, steps: [{ note: 'A note.' }, DESCRIPTIVE] }
    const problems = await client.callTool({ name: 'check_recipe', arguments: { recipe: JSON.stringify(own) } })
    expect(problems.isError).toBeFalsy()
    expect(textOf(problems)).toContain('The worksheet has no column named “Diameter”.')

    const neither = await client.callTool({ name: 'check_recipe', arguments: { data_file: 'lot.csv' } })
    expect(neither.isError).toBe(true)
    expect(textOf(neither)).toContain('"recipe_file"')
    const wrong = await client.callTool({ name: 'check_recipe', arguments: { recipe: 5 } })
    expect(textOf(wrong)).toBe('“recipe” must be an object or text.')
  })

  it('runs a recipe, writes the files and returns the report’s text without the data, starting Python once', async () => {
    const start = vi.fn(async () => ({ run: async () => ({ value: null, stdout: '' }) }))
    const io = fakeIo({ 'lot.csv': CSV }, { python: { missing: () => [], download: async () => {}, start } })
    const { client } = await connect(io)
    const recipe = { name: 'Lot 12', description: 'Diameters of lot 12.', steps: [{ note: 'The numbers first.' }, DESCRIPTIVE] }
    const progress: string[] = []
    const result = await client.callTool(
      { name: 'run_recipe', arguments: { recipe, data_file: 'lot.csv', outputs: ['out/lot.statlab', 'lot.md'] } },
      undefined,
      { onprogress: (update) => progress.push(update.message ?? '') },
    )
    // Fake Python gives no result, so the analysis fails and the run reports an error.
    expect(result.isError).toBe(true)
    const text = textOf(result)
    expect(text).toContain('Wrote out/lot.statlab')
    expect(text).toContain('What the report says (graphs by their titles):')
    expect(text).toContain('# Lot 12')
    expect(text).toContain('The numbers first.')
    expect(text).not.toContain('25.012')
    expect(progress).toContain('Starting Python…')
    const project = parseProject(new TextDecoder().decode(io.files.get('/work/out/lot.statlab')))
    if ('error' in project) throw new Error(project.error)
    expect(project.info).toEqual({ title: 'Lot 12', description: 'Diameters of lot 12.' })
    expect(project.output.map((entry) => entry.kind)).toEqual(['message', 'note', 'analysis'])

    await client.callTool({ name: 'run_recipe', arguments: { recipe, data_file: 'lot.csv', outputs: ['again.pdf'] } })
    expect(start).toHaveBeenCalledTimes(1)
    const none = await client.callTool({ name: 'run_recipe', arguments: { recipe, data_file: 'lot.csv' } })
    expect(none.isError).toBe(true)
  })

  it('serves the lines on standard input, answering on standard output and talking on standard error', async () => {
    const lines = [
      JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'initialize', params: { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'x', version: '1' } } }),
      '',
      JSON.stringify({ jsonrpc: '2.0', id: 2, method: 'tools/call', params: { name: 'describe_data', arguments: { data_file: 'lot.csv' } } }),
    ]
    const io = fakeIo({ 'lot.csv': CSV }, { input: async function* () {
      yield* lines
    } })
    expect(await serveMcp({ command: 'mcp', out: [], statistics: false, quiet: false }, io, 'en', runFileCommand)).toBe(0)
    expect(io.sent.map((line) => JSON.parse(line).id)).toEqual([1, 2])
    expect(io.logged).toEqual(['StatLab’s MCP server is running: an AI app talks to it on this terminal’s input and output. Stop it with Ctrl+C.'])
  })
})
