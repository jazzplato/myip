# Kubernetes egress

Use this guide to compare a Kubernetes workload's local source address with the public address seen by HTTPS probe providers. You can run the demo with an existing Linux release binary.

## Run a disposable demo

Use a test cluster and namespace where you can create and exec into a pod. The pod needs outbound HTTPS for Alpine packages and the public IP probes. Download and extract the Linux release archive for your cluster node's architecture so `./myip` is the extracted binary. See [Install myip](install.md) for release verification.

This creates a pod named `myip-egress-demo` in the namespace selected by your current kubectl context. It uses the Kubernetes [Downward API](https://kubernetes.io/docs/concepts/workloads/pods/downward-api/) to provide pod and node details.

```sh
kubectl create -f - <<'YAML'
apiVersion: v1
kind: Pod
metadata:
  name: myip-egress-demo
spec:
  restartPolicy: Never
  automountServiceAccountToken: false
  containers:
    - name: demo
      image: alpine:3.23
      command: ["sleep", "3600"]
      env:
        - name: POD_NAME
          valueFrom:
            fieldRef:
              fieldPath: metadata.name
        - name: POD_NAMESPACE
          valueFrom:
            fieldRef:
              fieldPath: metadata.namespace
        - name: POD_IP
          valueFrom:
            fieldRef:
              fieldPath: status.podIP
        - name: NODE_NAME
          valueFrom:
            fieldRef:
              fieldPath: spec.nodeName
        - name: HOST_IP
          valueFrom:
            fieldRef:
              fieldPath: status.hostIP
YAML
```

Install the CA bundle in the disposable container, copy the release binary, and run the probe. The `-4` flag makes the demo show only IPv4 egress and public lookups. Use `-6` for IPv6.

```sh
kubectl wait --for=condition=Ready pod/myip-egress-demo --timeout=90s
kubectl exec myip-egress-demo -- apk add --no-cache ca-certificates
kubectl cp ./myip myip-egress-demo:/tmp/myip
kubectl exec myip-egress-demo -- chmod +x /tmp/myip
kubectl exec myip-egress-demo -- /tmp/myip -4 all --verify
```

Delete the demo pod when finished.

```sh
kubectl delete pod myip-egress-demo
```

## Read the result

This example excerpt uses documentation-only addresses.

```text
[public]
  203.0.113.7 (IPv4, observed by one.one.one.one, verified: 3 of 3 providers agree)
…
[highlights]
  NAT: this machine sends from 10.244.1.7 (private) but the internet sees 203.0.113.7 (IPv4); something in between (NAT, a proxy or a VPN) rewrites the address
  kubernetes  pod 10.244.1.7, node 192.168.49.2, egress 10.244.1.7, public 203.0.113.7
```

| Address | What it tells you |
| --- | --- |
| Pod | The pod IP reported by Kubernetes. |
| Node | The host IP reported by Kubernetes. |
| Egress | The local source IP the kernel chose for the route probe. |
| Public | The IP seen by the HTTPS probe providers. With `--verify`, a verified answer requires agreement from at least two independent operators. |

If the local egress and public IPs differ, the report flags the difference. NAT, a proxy, and a VPN can all account for it. For an external allowlist, use the public IP as a starting point and confirm what your destination sees. A disposable pod may use a different public IP from your workload. Per-workload policies, service meshes, destination-specific routing, and multiple NAT addresses can all matter.

If the public result is unavailable or providers disagree, add `-v` before `all` to see the attempts. A failed public lookup can still leave useful local and pod information. See [Scripts and agents](automation.md) for exit and partial-result semantics.

## Check an existing workload

If `myip` is already in the workload container, run it there to check the network from that container. Substitute the namespace, pod, and container names.

```sh
kubectl exec -n my-namespace my-pod -c my-container -- myip -4 all --verify
```

By default `myip` ignores proxy environment variables. If the workload uses an environment-configured HTTP proxy and you want to probe through it, pass `--proxy env`.

## Provide pod and node details

The pod and node values in the report come from these optional Downward API environment variables. For dual-stack pods, provide `POD_IPS` as well as `POD_IP`.

| Environment variable | Field path |
| --- | --- |
| `POD_NAME` | `metadata.name` |
| `POD_NAMESPACE` | `metadata.namespace` |
| `POD_IP` | `status.podIP` |
| `POD_IPS` | `status.podIPs` |
| `NODE_NAME` | `spec.nodeName` |
| `HOST_IP` | `status.hostIP` |

`myip where` labels these values as declared. It recognizes pods from signals such as `KUBERNETES_SERVICE_HOST`, the ServiceAccount namespace file, a cluster DNS search domain, or a `kubepods` cgroup. A `POD_NAME` variable by itself is ignored. Missing fields in a recognized pod appear as `unknown` in text and `null` in JSON. The egress and public probes still work when the environment and network allow them. `myip` does not call the Kubernetes API or read the ServiceAccount token.
