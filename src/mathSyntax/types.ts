export interface MathSyntaxNode {
  id: string;
  from: number;
  to: number;
  snippet: string;
  isBlock: boolean;
  contentHash: string;
}

export interface MathSyntaxTransportNode {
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
