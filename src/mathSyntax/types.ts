export interface MathSyntaxNode {
  id: string;
  from: number;
  to: number;
  snippet: string;
  isBlock: boolean;
  contentHash: string;
}

export interface TypstAstNode {
  range_id: string;
  type: string;
  from: number;
  to: number;
  snippet: string;
  is_block: boolean;
  content_hash: string;
}

export interface MathSyntaxAnalyzer {
  analyze(source: string): Promise<MathSyntaxNode[]>;
}

export function toTypstAstNodeLike(node: MathSyntaxNode) {
  return {
    range_id: node.id,
    type: "equation" as const,
    from: node.from,
    to: node.to,
    snippet: node.snippet,
    is_block: node.isBlock,
    content_hash: node.contentHash,
  };
}
