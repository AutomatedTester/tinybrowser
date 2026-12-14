import * as Layer from "effect/Layer"
import * as ManagedRuntime from "effect/ManagedRuntime"
import * as Socket from "effect/socket/Socket"

export interface ConnectOptions {
  readonly url: string | URL
}

export type Target = Socket.Socket | ConnectOptions

export async function connectService<Service, Error, Client>(
  target: Target,
  serviceLayer: Layer.Layer<Service, Error, Socket.Socket>,
  open: (runtime: ManagedRuntime.ManagedRuntime<Service, Error>) => Promise<Client>,
): Promise<Client> {
  const layer = Socket.isSocket(target)
    ? serviceLayer.pipe(Layer.provide(Layer.succeed(Socket.Socket, target)))
    : serviceLayer.pipe(
        Layer.provide(
          Socket.layerWebSocket(target.url instanceof URL ? target.url.href : target.url).pipe(
            Layer.provide(Socket.layerWebSocketConstructorGlobal),
          ),
        ),
      )
  const runtime = ManagedRuntime.make(layer)
  try {
    return await open(runtime)
  } catch (error) {
    await runtime.dispose()
    throw error
  }
}
