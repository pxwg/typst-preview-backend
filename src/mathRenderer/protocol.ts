export interface TypstMathRenderStyle {
  textFont: string;
  mathFont: string;
  fontSizePt: number;
  textColor: string;
}

export interface TypstMathRenderRequest {
  snippet: string;
  isBlock: boolean;
  style: TypstMathRenderStyle;
}

export interface TypstMathRenderResult {
  svg: string;
  widthPt: number;
  heightPt: number;
  baselineShiftEm?: number;
}

export interface TypstMathWorkerRequestMessage {
  id: number;
  type: "render";
  request: TypstMathRenderRequest;
}

export interface TypstMathWorkerSuccessMessage {
  id: number;
  type: "success";
  result: TypstMathRenderResult;
}

export interface TypstMathWorkerErrorMessage {
  id: number;
  type: "error";
  error: string;
}

export type TypstMathWorkerResponseMessage =
  | TypstMathWorkerSuccessMessage
  | TypstMathWorkerErrorMessage;
